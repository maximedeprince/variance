//! Synthetic archive fixtures model the on-disk fields used by the importer.

use super::*;
use serde_json::json;
use std::io::{Cursor, Write};
use variance_core::table::{GridCol, TableKind, YFormat};

fn archive(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (name, data) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn xy_sheet() -> String {
    json!({
        "@class": "DataSheet",
        "title": {"string": "Dose response", "version": 1},
        "table": {
            "uid": "table-xy",
            "format": "xy",
            "dataFormat": "y_replicates",
            "replicatesCount": 2,
            "dataSets": ["a", "b"],
            "xDataSetFormat": "y_single",
            "xDataSet": "x",
            "rowTitlesDataSet": "row-labels"
        }
    })
    .to_string()
}

fn xy_entries(sheet: &str) -> [(&str, &[u8]); 7] {
    [
        ("data/sheets/xy/sheet.json", sheet.as_bytes()),
        ("data/tables/table-xy/content.json", br#"{"version":1,"numberOfRows":2,"numberOfColumns":6}"#),
        ("data/tables/table-xy/data.csv", b"\"zero, baseline\",0,1.23456789012345,,8,9\nsecond,5,7,10,11,12\n"),
        ("data/sets/x.json", br#"{"title":"Dose (nM)","format":"y_single"}"#),
        ("data/sets/row-labels.json", br#"{"title":"Subjects","format":"text"}"#),
        ("data/sets/a.json", br#"{"title":{"string":"Control","version":1},"format":"y_replicates","replicate ranges":[{"range":"0","replicate":{"cellAttributes":[{"rows":"1","attributes":["EXCLUDED"]}]}}]}"#),
        ("data/sets/b.json", br#"{"title":"Treated","format":"y_replicates"}"#),
    ]
}

#[test]
fn imports_tables_in_document_order_and_reports_skipped_sheets() {
    let xy = xy_sheet();
    let mut entries = Vec::from(xy_entries(&xy));
    entries.extend([
        ("document.json", br#"{"@class":"Document","sheets":{"data":["first","unsupported","xy"],"graphs":["graph"]}}"#.as_slice()),
        ("data/sheets/first/sheet.json", br#"{"title":"Summary","table":{"uid":"summary","format":"column","dataFormat":"y_sd_n","dataSets":["averages"]}}"#),
        ("data/tables/summary/content.json", br#"{"version":1,"numberOfRows":1,"numberOfColumns":3}"#),
        ("data/tables/summary/data.csv", b"31,2,5\n"),
        ("data/sets/averages.json", br#"{"title":"Mean values","format":"y_sd_n"}"#),
        ("data/sheets/unsupported/sheet.json", br#"{"title":"Unknown data","table":{"uid":"unknown","format":"future","dataFormat":"y_single","dataSets":[]}}"#),
        ("data/tables/unknown/content.json", br#"{"version":1,"numberOfRows":0,"numberOfColumns":0}"#),
    ]);

    let imported = read(Cursor::new(archive(&entries))).unwrap();
    let sheets = &imported.project.sheets;
    assert_eq!(sheets.len(), 2);
    assert_eq!(sheets[0].name, "Summary");
    let summary = sheets[0].as_table().unwrap();
    assert_eq!(summary.kind, TableKind::Column);
    assert_eq!(summary.y_format, YFormat::MeanSdN);
    assert_eq!(summary.value(0, 2, 0), Some(5.0));

    assert_eq!(sheets[1].name, "Dose response");
    let table = sheets[1].as_table().unwrap();
    assert_eq!(table.kind, TableKind::XY);
    assert_eq!(table.x_title, "Dose (nM)");
    assert_eq!(table.x_value(1), Some(5.0));
    assert_eq!(table.row_titles, ["zero, baseline", "second"]);
    assert_eq!(table.datasets[0].title, "Control");
    assert_eq!(table.datasets[1].title, "Treated");
    assert_eq!(table.replicates, 2);
    assert_eq!(table.value(0, 0, 0), Some(1.23456789012345));
    assert!(table.cell(GridCol::Y(0, 1), 0).is_empty());
    assert_eq!(table.value(1, 0, 0), Some(8.0));
    assert_eq!(table.value(0, 0, 1), None);
    assert_eq!(table.cell(GridCol::Y(0, 0), 1).raw_num(), Some(7.0));

    let notice = imported.import_notice.unwrap();
    assert!(notice.contains("Imported 2 Prism data tables"));
    assert!(notice.contains("1 data table was skipped"));
    assert!(notice.contains("• Unknown data: unsupported Prism table type"));
    assert!(!notice.contains("invalid file:"));
}

#[test]
fn imports_info_sheets_with_notes_and_constants_and_handles_extra_document_fields() {
    let entries: &[(&str, &[u8])] = &[
        (
            "document.json",
            br#"{"@class":"Document","sheets":{"$id":"sheets","data":["s1"],"info":["i1"]}}"#,
        ),
        (
            "data/sheets/s1/sheet.json",
            br#"{"title":{"version":1},"table":{"uid":"t1","format":"column","dataFormat":"y_single","dataSets":["d1"]}}"#,
        ),
        ("data/sets/d1.json", br#"{"title":"Ctrl","format":"y_single"}"#),
        ("data/tables/t1/content.json", br#"{"version":1,"numberOfRows":1,"numberOfColumns":1}"#),
        ("data/tables/t1/data.csv", b"4.5\n"),
        (
            "info/i1/sheet.json",
            br#"{"@class":"InfoSheet","title":"Project info 1","experimentDate":"2024-12-01","notesText":{"string":"Run 1\r\nChecked","version":1},"constants":[{"name":"Experiment Date","value":"Dec-01-2024"},{"name":"Experimenter","value":"Ada"},{"name":"","value":""}]}"#,
        ),
    ];

    let imported = read(Cursor::new(archive(entries))).unwrap();
    assert_eq!(imported.project.sheets.len(), 2);
    assert_eq!(imported.project.sheets[0].name, "Data table 1");
    assert_eq!(imported.project.sheets[1].name, "Project info 1");
    let info = imported.project.sheets[1].as_info().unwrap();
    assert_eq!(info.notes, "Run 1\nChecked");
    assert_eq!(info.constants.len(), 2);
    assert_eq!(info.constant("Experiment Date"), Some("Dec-01-2024"));
    assert_eq!(info.constant("Experimenter"), Some("Ada"));
    let notice = imported.import_notice.unwrap();
    assert!(notice.contains("Imported 1 Prism data table and 1 info sheet"));
    assert!(notice.contains("notes and constants"));
}

#[test]
fn reports_project_table_limit_cleanly() {
    let ids: Vec<String> = (0..=MAX_DATA_TABLES).map(|i| format!("s{i}")).collect();
    let doc = json!({"@class": "Document", "sheets": {"data": ids}}).to_string();
    let mut owned: Vec<(String, Vec<u8>)> = vec![
        ("document.json".into(), doc.into_bytes()),
        ("data/sets/d1.json".into(), br#"{"title":"A","format":"y_single"}"#.to_vec()),
        (
            "data/tables/t1/content.json".into(),
            br#"{"version":1,"numberOfRows":1,"numberOfColumns":1}"#.to_vec(),
        ),
        ("data/tables/t1/data.csv".into(), b"1\n".to_vec()),
    ];
    for id in &ids {
        let sheet = json!({
            "title": id,
            "table": {"uid": "t1", "format": "column", "dataFormat": "y_single", "dataSets": ["d1"]}
        })
        .to_string();
        owned.push((format!("data/sheets/{id}/sheet.json"), sheet.into_bytes()));
    }
    let refs: Vec<(&str, &[u8])> = owned.iter().map(|(k, v)| (k.as_str(), v.as_slice())).collect();
    let imported = read(Cursor::new(archive(&refs))).unwrap();
    assert_eq!(imported.project.sheets.len(), MAX_DATA_TABLES);
    let notice = imported.import_notice.unwrap();
    assert!(notice.contains("1 data table was skipped"), "{notice}");
    assert!(notice.contains("at most 100 data tables"), "{notice}");
    assert!(notice.contains("1 remaining table was not imported"), "{notice}");
    assert!(!notice.contains("additional"), "{notice}");
}

#[test]
fn rejects_truncated_data_instead_of_shifting_columns() {
    let xy = xy_sheet();
    let mut entries = Vec::from(xy_entries(&xy));
    entries[2].1 = b"first,0,1,2,8,9\nsecond,5,7,11,12\n";
    entries.push(("document.json", br#"{"@class":"Document","sheets":{"data":["xy"]}}"#));
    let Err(error) = read(Cursor::new(archive(&entries))) else {
        panic!("truncated table was imported")
    };
    assert!(error.to_string().contains("no Prism data tables could be imported"), "{error}");
}

#[test]
fn refuses_to_write_prism_files() {
    for path in ["source.PRISM", "template.prismt", "legacy.pzf", "legacy.pzt"] {
        let error = crate::project::save(&Project::new(), std::path::Path::new(path)).unwrap_err();
        assert!(error.to_string().contains("Save the project as a .var file"));
    }
    for path in ["legacy.pzf", "legacy.pzt"] {
        let error = crate::project::open_with_report(std::path::Path::new(path))
            .err()
            .expect("legacy binary Prism file should fail with guidance");
        assert!(error.to_string().contains("save a copy as .pzfx or .prism"), "{error}");
    }
}

#[test]
fn one_column_csv_preserves_blank_rows_and_multiline_labels() {
    let storage = Storage { version: 1, number_of_rows: 4, number_of_columns: 1 };
    let rows = csv_rows(b"\"Top\r\n\r\nBottom\"\r\n\r\n42\r\n\r\n", &storage).unwrap();
    assert_eq!(
        rows.iter().map(|record| &record[0]).collect::<Vec<_>>(),
        ["Top\r\n\r\nBottom", "", "42", ""]
    );
}

#[test]
fn imports_graph_sheets_linked_to_tables_with_axes_and_scales() {
    use variance_core::graph::{AxisScale, GraphKind, Orientation};

    let xy = xy_sheet();
    let mut entries = Vec::from(xy_entries(&xy));
    let graph_xy = json!({
        "@class": "GraphSheet",
        "title": {"string": "Dose Curve", "version": 1},
        "graphType": "xy_points_lines",
        "plottedDataSets": ["a", "b"],
        "showLegend": true,
        "xAxis": {
            "title": {"string": "Concentration (nM)", "version": 1},
            "scale": "log10"
        },
        "yAxis": {
            "title": "Response (%)",
            "scale": "linear",
            "autoRange": false,
            "min": 0.0,
            "max": 120.0
        }
    })
    .to_string();
    let graph_bar = json!({
        "@class": "GraphSheet",
        "title": "Violin Summary",
        "tableUid": "summary",
        "graphType": "violin",
        "orientation": "horizontal"
    })
    .to_string();
    let graph_orphan = json!({
        "@class": "GraphSheet",
        "title": "Analysis-only graph",
        "tableUid": "unimported-analysis-table"
    })
    .to_string();

    entries.extend([
        (
            "document.json",
            br#"{"@class":"Document","sheets":{"data":["first","xy"],"graphs":["g1","g2","g_orphan","g_missing"]}}"#
                .as_slice(),
        ),
        (
            "data/sheets/first/sheet.json",
            br#"{"title":"Summary","table":{"uid":"summary","format":"column","dataFormat":"y_sd_n","dataSets":["averages"]}}"#,
        ),
        ("data/tables/summary/content.json", br#"{"version":1,"numberOfRows":1,"numberOfColumns":3}"#),
        ("data/tables/summary/data.csv", b"31,2,5\n"),
        ("data/sets/averages.json", br#"{"title":"Mean values","format":"y_sd_n"}"#),
        ("graphs/g1/sheet.json", graph_xy.as_bytes()),
        ("graphs/g2/sheet.json", graph_bar.as_bytes()),
        ("graphs/g_orphan/sheet.json", graph_orphan.as_bytes()),
    ]);

    let imported = read(Cursor::new(archive(&entries))).unwrap();
    let tables: Vec<_> =
        imported.project.sheets.iter().filter(|s| s.as_table().is_some()).collect();
    let graphs: Vec<_> =
        imported.project.sheets.iter().filter(|s| s.as_graph().is_some()).collect();
    assert_eq!(tables.len(), 2);
    assert_eq!(graphs.len(), 2);

    let g1 = graphs[0].as_graph().unwrap();
    assert_eq!(graphs[0].name, "Dose Curve");
    assert_eq!(g1.source, tables[1].id);
    assert_eq!(g1.kind, GraphKind::XyPointsLines);
    assert_eq!(g1.datasets.len(), 2);
    assert_eq!(g1.x_axis.title, "Concentration (nM)");
    assert_eq!(g1.x_axis.scale, AxisScale::Log10);
    assert_eq!(g1.y_axis.title, "Response (%)");
    assert!(!g1.y_axis.auto_range);
    assert_eq!((g1.y_axis.min, g1.y_axis.max), (0.0, 120.0));

    let g2 = graphs[1].as_graph().unwrap();
    assert_eq!(graphs[1].name, "Violin Summary");
    assert_eq!(g2.source, tables[0].id);
    assert_eq!(g2.kind, GraphKind::ColumnViolin);
    assert_eq!(g2.orientation, Orientation::Horizontal);

    let notice = imported.import_notice.unwrap();
    assert!(notice.contains("2 Prism data tables and 2 graphs"), "{notice}");
    assert!(notice.contains("2 unlinked or unsupported graphs remain"), "{notice}");
}

#[test]
fn ignores_unrelated_top_level_ids_and_reports_unimported_graphs() {
    let graph_unrelated_id = json!({
        "@class": "GraphSheet",
        "uid": "t1",
        "title": "Unrelated ID graph",
        "xAxis": { "id": "d1", "title": "X" }
    })
    .to_string();
    let entries: &[(&str, &[u8])] = &[
        ("document.json", br#"{"@class":"Document","sheets":{"data":["s1"],"graphs":["g1"]}}"#),
        (
            "data/sheets/s1/sheet.json",
            br#"{"title":"Data 1","table":{"uid":"t1","format":"column","dataFormat":"y_single","dataSets":["d1"]}}"#,
        ),
        ("data/sets/d1.json", br#"{"title":"Ctrl","format":"y_single"}"#),
        ("data/tables/t1/content.json", br#"{"version":1,"numberOfRows":1,"numberOfColumns":1}"#),
        ("data/tables/t1/data.csv", b"4.5\n"),
        ("graphs/g1/sheet.json", graph_unrelated_id.as_bytes()),
    ];

    let imported = read(Cursor::new(archive(entries))).unwrap();
    assert_eq!(imported.project.sheets.iter().filter(|s| s.as_graph().is_some()).count(), 0);
    let notice = imported.import_notice.unwrap();
    assert!(
        notice.contains("1 graph (unsupported or not linked to an imported table)"),
        "{notice}"
    );
}
