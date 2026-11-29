//! Changes to the shape of a table: its type and formats (the values are converted), its
//! rows and data sets, and the order of its rows.

use super::{Cell, DataSet, DataTable, RowSummary, TableKind, VariableType, XFormat, YFormat};

impl DataTable {
    /// Changes the type of the table, keeping its values: a type with a single value per
    /// row and data set gets the mean of the replicates (or of the summary); the X column is
    /// kept, unused, by the types without X. Returns `true` when values were merged that way.
    pub fn set_kind(&mut self, kind: TableKind) -> bool {
        if kind == self.kind {
            return false;
        }
        let multiple = |t: &DataTable| t.subcolumns() > 1 || t.y_format != YFormat::Replicates;
        let mut merged = false;
        let single = !matches!(
            kind,
            TableKind::XY | TableKind::Grouped | TableKind::Column | TableKind::Nested
        );
        if single && multiple(self) {
            let means: Vec<Vec<Option<f64>>> = (0..self.datasets.len())
                .map(|d| {
                    (0..self.n_rows)
                        .map(|r| {
                            let s = self.row_summary(d, r)?;
                            merged |= s.values.len() > 1 || self.y_format != YFormat::Replicates;
                            s.mean.is_finite().then_some(s.mean)
                        })
                        .collect()
                })
                .collect();
            self.y_format = YFormat::Replicates;
            self.replicates = 1;
            for (ds, m) in self.datasets.iter_mut().zip(&means) {
                ds.subcolumns.truncate(1);
                ds.subcolumn_titles.clear();
                if let Some(col) = ds.subcolumns.first_mut() {
                    for (r, v) in m.iter().enumerate() {
                        if let Some(cell) = col.get_mut(r) {
                            *cell = v.map_or_else(Cell::default, Cell::number);
                        }
                    }
                }
            }
        }
        // Formats of mean and error exist for XY, Column and Grouped tables only.
        if !matches!(kind, TableKind::XY | TableKind::Grouped | TableKind::Column)
            && self.y_format != YFormat::Replicates
        {
            merged |= self.set_y_format(YFormat::Replicates);
        }
        if !kind.has_x() && self.x_format != XFormat::Numbers {
            self.x_format = XFormat::Numbers;
        }
        self.kind = kind;
        self.resize_subcolumns();
        merged
    }

    /// Adds an empty data set at the end.
    pub fn push_dataset(&mut self, title: &str) {
        let sub = self.subcolumns();
        self.datasets.push(DataSet {
            title: title.to_string(),
            subcolumns: vec![vec![Cell::default(); self.n_rows]; sub],
            subcolumn_titles: self
                .y_format
                .subcolumn_titles()
                .iter()
                .map(ToString::to_string)
                .collect(),
            var_type: VariableType::Auto,
            levels: Vec::new(),
        });
    }

    /// Ensures the table has at least `n` rows.
    pub fn ensure_rows(&mut self, n: usize) {
        if n <= self.n_rows {
            return;
        }
        self.n_rows = n;
        self.row_titles.resize(n, String::new());
        if self.kind.has_x() {
            self.x.resize(n, Cell::default());
        }
        if self.has_x_error_column() {
            self.x_error.resize(n, Cell::default());
        }
        for ds in &mut self.datasets {
            for sc in &mut ds.subcolumns {
                sc.resize(n, Cell::default());
            }
        }
    }

    /// Changes the number of replicate subcolumns (keeps existing values).
    pub fn set_replicates(&mut self, n: usize) {
        self.replicates = n.max(1);
        self.resize_subcolumns();
    }

    /// Changes the Y entry format, converting the values: replicates become their mean,
    /// SD (SEM, %CV…) and N; summaries convert into each other through the SD and N.
    /// Going back to replicates keeps the means only (one value per row): returns `true`
    /// when values were lost that way.
    pub fn set_y_format(&mut self, f: YFormat) -> bool {
        let old = self.y_format;
        if old == f {
            return false;
        }
        let summaries: Vec<Vec<Option<RowSummary>>> = (0..self.datasets.len())
            .map(|d| (0..self.n_rows).map(|r| self.row_summary(d, r)).collect())
            .collect();
        let mut lost = false;
        self.y_format = f;
        self.resize_subcolumns();
        let fmt = |v: f64| if v.is_finite() { Cell::number(v) } else { Cell::default() };
        for (d, ds) in self.datasets.iter_mut().enumerate() {
            ds.subcolumn_titles = f.subcolumn_titles().iter().map(ToString::to_string).collect();
            for (r, s) in summaries[d].iter().enumerate() {
                let cells: Vec<Cell> = match s {
                    None => Vec::new(),
                    Some(s) if f == YFormat::Replicates => {
                        if old == YFormat::Replicates {
                            continue;
                        }
                        lost |= s.sd.is_finite() || s.n.is_finite() || s.plus.is_finite();
                        vec![fmt(s.mean)]
                    }
                    Some(s) => {
                        let sem = s.sd / s.n.sqrt();
                        let cv = s.sd / s.mean.abs() * 100.0;
                        match f {
                            YFormat::MeanSd => vec![fmt(s.mean), fmt(s.sd)],
                            YFormat::MeanSem => vec![fmt(s.mean), fmt(sem)],
                            YFormat::MeanCv => vec![fmt(s.mean), fmt(cv)],
                            YFormat::MeanSdN => vec![fmt(s.mean), fmt(s.sd), fmt(s.n)],
                            YFormat::MeanSemN => vec![fmt(s.mean), fmt(sem), fmt(s.n)],
                            YFormat::MeanCvN => vec![fmt(s.mean), fmt(cv), fmt(s.n)],
                            YFormat::MeanPlusMinus => {
                                let (p, m) = if s.plus.is_finite() {
                                    (s.plus, s.minus)
                                } else {
                                    (s.sd, s.sd)
                                };
                                vec![fmt(s.mean), fmt(p), fmt(m)]
                            }
                            _ => {
                                let (p, m) = if s.plus.is_finite() {
                                    (s.plus, s.minus)
                                } else {
                                    (s.sd, s.sd)
                                };
                                vec![fmt(s.mean), fmt(s.mean + p), fmt(s.mean - m)]
                            }
                        }
                    }
                };
                for (k, col) in ds.subcolumns.iter_mut().enumerate() {
                    if let Some(c) = col.get_mut(r) {
                        let color = c.color;
                        *c = cells.get(k).cloned().unwrap_or_default();
                        c.color = color;
                    }
                }
            }
        }
        lost
    }

    /// Sets the number of rows, never below the rows holding data.
    pub fn set_row_count(&mut self, n: usize) {
        let n = n.max(self.used_rows()).max(1);
        if n >= self.n_rows {
            self.ensure_rows(n);
            return;
        }
        self.n_rows = n;
        self.row_titles.truncate(n);
        self.x.truncate(n);
        self.x_error.truncate(n);
        for ds in &mut self.datasets {
            for s in &mut ds.subcolumns {
                s.truncate(n);
            }
        }
    }

    /// Changes the X format.
    pub fn set_x_format(&mut self, f: XFormat) {
        self.x_format = f;
        if self.has_x_error_column() {
            self.x_error.resize(self.n_rows, Cell::default());
        } else {
            self.x_error.clear();
        }
    }

    /// Gives every data set as many subcolumns as the Y format needs (new ones empty, with one cell
    /// per row).
    fn resize_subcolumns(&mut self) {
        let sub = self.subcolumns();
        let n = self.n_rows;
        for ds in &mut self.datasets {
            ds.subcolumns.resize(sub, vec![Cell::default(); n]);
        }
    }

    /// Inserts `count` empty rows before `at`.
    pub fn insert_rows(&mut self, at: usize, count: usize) {
        let at = at.min(self.n_rows);
        self.n_rows += count;
        let blank = || vec![Cell::default(); count];
        self.row_titles.splice(at..at, vec![String::new(); count]);
        if self.kind.has_x() {
            self.x.splice(at..at, blank());
        }
        if !self.x_error.is_empty() {
            self.x_error.splice(at..at, blank());
        }
        for ds in &mut self.datasets {
            for s in &mut ds.subcolumns {
                s.splice(at..at, blank());
            }
        }
        for pf in &mut self.point_formats {
            if pf.row >= at {
                pf.row += count;
            }
        }
    }

    /// Deletes rows `[at, at + count)`.
    pub fn delete_rows(&mut self, at: usize, count: usize) {
        if at >= self.n_rows {
            return;
        }
        let end = (at + count).min(self.n_rows);
        self.row_titles.drain(at..end);
        if self.kind.has_x() {
            self.x.drain(at..end);
        }
        if !self.x_error.is_empty() {
            self.x_error.drain(at..end);
        }
        for ds in &mut self.datasets {
            for s in &mut ds.subcolumns {
                s.drain(at..end);
            }
        }
        self.n_rows -= end - at;
        self.point_formats.retain(|pf| !(at..end).contains(&pf.row));
        for pf in &mut self.point_formats {
            if pf.row >= end {
                pf.row -= end - at;
            }
        }
    }

    /// Inserts an empty data set before index `at`.
    pub fn insert_dataset(&mut self, at: usize, title: &str) {
        self.push_dataset(title);
        let ds = self.datasets.pop().unwrap_or_default();
        let at = at.min(self.datasets.len());
        self.datasets.insert(at, ds);
        for pf in &mut self.point_formats {
            if pf.dataset >= at {
                pf.dataset += 1;
            }
        }
    }

    /// Removes a data set.
    pub fn delete_dataset(&mut self, at: usize) {
        if at < self.datasets.len() {
            self.datasets.remove(at);
            self.point_formats.retain(|pf| pf.dataset != at);
            for pf in &mut self.point_formats {
                if pf.dataset > at {
                    pf.dataset -= 1;
                }
            }
        }
    }

    /// Puts the rows in the order `order` (`order[i]` is the old index of new row `i`), with their
    /// individually formatted points.
    fn permute_rows(&mut self, order: &[usize]) {
        // Points formatted one by one stay on their values.
        let mut new_row = vec![usize::MAX; order.len()];
        for (new, &old) in order.iter().enumerate() {
            if let Some(slot) = new_row.get_mut(old) {
                *slot = new;
            }
        }
        for pf in &mut self.point_formats {
            if let Some(&n) = new_row.get(pf.row).filter(|n| **n != usize::MAX) {
                pf.row = n;
            }
        }
        let take = |v: &Vec<Cell>| order.iter().map(|&i| v[i].clone()).collect::<Vec<_>>();
        self.row_titles = order.iter().map(|&i| self.row_titles[i].clone()).collect();
        if self.kind.has_x() {
            self.x = take(&self.x);
        }
        if !self.x_error.is_empty() {
            self.x_error = take(&self.x_error);
        }
        for ds in &mut self.datasets {
            for s in &mut ds.subcolumns {
                *s = order.iter().map(|&i| s[i].clone()).collect();
            }
        }
    }

    /// Sorts rows by X (empty X last).
    pub fn sort_by_x(&mut self) {
        let mut order: Vec<usize> = (0..self.n_rows).collect();
        order.sort_by(|&a, &b| {
            match (self.x.get(a).and_then(Cell::raw_num), self.x.get(b).and_then(Cell::raw_num)) {
                (Some(x), Some(y)) => x.total_cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => a.cmp(&b),
            }
        });
        self.permute_rows(&order);
    }

    /// Sorts rows by row title (empty titles last).
    pub fn sort_by_row_title(&mut self) {
        let mut order: Vec<usize> = (0..self.n_rows).collect();
        order.sort_by(|&a, &b| {
            let (ta, tb) = (&self.row_titles[a], &self.row_titles[b]);
            match (ta.is_empty(), tb.is_empty()) {
                (false, false) => ta.to_lowercase().cmp(&tb.to_lowercase()),
                (false, true) => std::cmp::Ordering::Less,
                (true, false) => std::cmp::Ordering::Greater,
                (true, true) => a.cmp(&b),
            }
        });
        self.permute_rows(&order);
    }

    /// Reverses the order of the used rows.
    pub fn reverse_rows(&mut self) {
        let used = self.used_rows();
        let mut order: Vec<usize> = (0..self.n_rows).collect();
        order[..used].reverse();
        self.permute_rows(&order);
    }
}
