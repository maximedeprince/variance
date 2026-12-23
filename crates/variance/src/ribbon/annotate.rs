//! Ribbon groups for drawing annotations, writing equations/hooks, text formatting, and sending.

use super::{State, item, menu_sep, row, swatch, tool};
use crate::app::App;
use crate::commands::Cmd;
use crate::dialogs::CharSet;
use crate::i18n::tr;
use crate::icons::Icon;
use crate::objects::{AlignKind, ObjectOp, TextStyle};
use crate::views::info::NotesMark;
use eframe::egui;
use variance_engine::core::SheetKind;
use variance_engine::core::graph::TextAlign;
use variance_engine::core::info::NotesFont;
use variance_engine::core::style::Color;

/// Preset text colors shown in the ribbon color picker popup.
const TEXT_COLORS: [(&str, Color); 8] = [
    ("Black", Color::rgb(0, 0, 0)),
    ("Dark gray", Color::rgb(0x59, 0x59, 0x59)),
    ("Red", Color::rgb(0xC0, 0x1E, 0x1E)),
    ("Orange", Color::rgb(0xE0, 0x7B, 0x24)),
    ("Green", Color::rgb(0x1E, 0x8A, 0x46)),
    ("Blue", Color::rgb(0x1F, 0x5F, 0xC8)),
    ("Purple", Color::rgb(0x6E, 0x4B, 0xC1)),
    ("White", Color::rgb(0xFF, 0xFF, 0xFF)),
];

/// Preset font point sizes offered in the ribbon size combo box.
const SIZES: [f32; 16] =
    [6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 36.0, 48.0];

/// Drawing tools column inside the Annotate group (text, lines, shapes, align, picture).
pub(super) fn draw(ui: &mut egui::Ui, app: &mut App, st: &State) {
    use crate::views::graph::DrawTool as T;
    let canvas = st.canvas();
    let active = app.ui.graph.tool.filter(|_| canvas);
    let on = |tools: &[T]| active.is_some_and(|t| tools.contains(&t));
    row(ui, |ui| {
        if tool(ui, Icon::Text, "Place a text", canvas, false, on(&[T::Text])).clicked() {
            app.cmd(Cmd::AddText);
        }
        if tool(ui, Icon::TextBox, "Place a text box", canvas, false, on(&[T::TextBox])).clicked() {
            app.cmd(Cmd::AddTextBox);
        }
        let r = tool(
            ui,
            Icon::Arrow,
            "Draw a line or an arrow",
            canvas,
            true,
            on(&[T::Line, T::Arrow, T::LineText]),
        );
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::Line), "Line", "", true) {
                app.cmd(Cmd::AddLine);
            }
            if item(ui, Some(Icon::Arrow), "Arrow", "", true) {
                app.cmd(Cmd::AddArrow);
            }
            if item(ui, Some(Icon::LineText), "Labeled Line", "", true) {
                app.cmd(Cmd::AddLineText);
            }
        });
    });
    row(ui, |ui| {
        let r =
            tool(ui, Icon::Rect, "Draw a shape", canvas, true, on(&[T::Rect, T::Ellipse, T::Arc]));
        egui::Popup::menu(&r).show(|ui| {
            if item(ui, Some(Icon::Rect), "Rectangle", "", true) {
                app.cmd(Cmd::AddRect);
            }
            if item(ui, Some(Icon::Ellipse), "Ellipse", "", true) {
                app.cmd(Cmd::AddEllipse);
            }
            if item(ui, Some(Icon::Arc), "Arc", "", true) {
                app.cmd(Cmd::AddArc);
            }
        });
        let r = tool(
            ui,
            Icon::Align,
            "Align, distribute, group and order the selected objects",
            canvas && st.objects,
            true,
            false,
        );
        egui::Popup::menu(&r).show(|ui| {
            for a in AlignKind::ALL {
                if item(ui, (a == AlignKind::Left).then_some(Icon::Align), a.label(), "", true) {
                    app.cmd(Cmd::Object(ObjectOp::Align(a)));
                }
            }
            menu_sep(ui);
            for (icon, label, op) in [
                (Icon::Grid, "Distribute Horizontally", ObjectOp::Distribute(true)),
                (Icon::Grid, "Distribute Vertically", ObjectOp::Distribute(false)),
                (Icon::Group, "Group", ObjectOp::Group),
                (Icon::Group, "Ungroup", ObjectOp::Ungroup),
                (Icon::Freeze, "Lock / Unlock", ObjectOp::Lock),
                (Icon::BringFront, "Bring to Front", ObjectOp::ToFront),
                (Icon::SendBack, "Send to Back", ObjectOp::ToBack),
            ] {
                if item(ui, Some(icon), label, "", true) {
                    app.cmd(Cmd::Object(op));
                }
            }
        });
        if tool(
            ui,
            Icon::Picture,
            "Place a picture (PNG, JPEG, GIF, BMP, TIFF…)",
            canvas,
            false,
            false,
        )
        .clicked()
        {
            app.cmd(Cmd::ImportPicture);
        }
    });
}

/// Scientific annotation column inside the Annotate group (equations, hooks, tables, symbols, brackets).
pub(super) fn write(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let canvas = st.canvas();
    let graph = st.is(SheetKind::Graph);
    let chars = canvas || st.is(SheetKind::Info);
    row(ui, |ui| {
        if tool(
            ui,
            Icon::Equation,
            "Place an equation (text with LaTeX commands, x^{2}, CO_{2})",
            canvas,
            false,
            false,
        )
        .clicked()
        {
            app.cmd(Cmd::AddText);
        }
        if tool(
            ui,
            Icon::Info,
            "Place a constant of notes or a result, kept up to date",
            canvas,
            false,
            false,
        )
        .clicked()
        {
            app.cmd(Cmd::InsertConstantDialog);
        }
        if tool(
            ui,
            Icon::Table,
            "Embed a data or results table, kept up to date",
            canvas,
            false,
            false,
        )
        .clicked()
        {
            app.cmd(Cmd::EmbeddedTableDialog);
        }
    });
    row(ui, |ui| {
        let r = tool(
            ui,
            Icon::Greek,
            "Insert a Greek letter, a math sign or a symbol",
            chars,
            true,
            false,
        );
        egui::Popup::menu(&r).show(|ui| {
            for set in [
                CharSet::Greek,
                CharSet::Math,
                CharSet::European,
                CharSet::Symbols,
                CharSet::Unicode,
            ] {
                if item(ui, (set == CharSet::Greek).then_some(Icon::Greek), set.label(), "", true) {
                    app.cmd(Cmd::CharMap(set));
                }
            }
        });
        let r = tool(
            ui,
            Icon::Pairwise,
            "Significance brackets, compact letters, number at risk",
            graph,
            true,
            false,
        );
        egui::Popup::menu(&r).show(|ui| {
            let compared = app.acts_on_graph(&Cmd::Pairwise);
            if item(ui, Some(Icon::Pairwise), "Significance Brackets…", "", compared) {
                app.cmd(Cmd::Pairwise);
            }
            if item(ui, Some(Icon::Text), "Compact Letter Display…", "", compared) {
                app.cmd(Cmd::Letters);
            }
            let at_risk = app.acts_on_graph(&Cmd::RiskTable);
            if item(ui, Some(Icon::Survival), "Number-at-Risk Table", "", at_risk) {
                app.cmd(Cmd::RiskTable);
            }
        });
    });
}

/// Font group controls: typeface, size, color, bold/italic/underline, super/subscript, alignment.
pub(super) fn text(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let info = st.is(SheetKind::Info);
    let objects = st.canvas() && st.text.is_some();
    let on = info || objects;
    let (bold, italic, underline) = st.text.map_or((false, false, false), |t| (t.1, t.2, t.3));
    let style = |s: TextStyle, m: NotesMark| {
        if info { Cmd::NotesMark(m) } else { Cmd::Object(ObjectOp::ToggleStyle(s)) }
    };
    row(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        font_combo(ui, app, st);
        let current = if info {
            st.sheet
                .and_then(|id| app.session.project.sheet(id))
                .and_then(|s| s.as_info())
                .map(|i| i.format.size)
        } else {
            st.text.map(|t| t.0)
        };
        ui.add_enabled_ui(on, |ui| {
            crate::theme::combo_box("ribbon_size")
                .width(46.0)
                .selected_text(current.map_or_else(String::new, |s| format!("{s}")))
                .show_ui(ui, |ui| {
                    for s in SIZES {
                        if ui.selectable_label(current == Some(s), format!("{s}")).clicked() {
                            set_size(app, st, s);
                        }
                    }
                })
                .response
                .on_hover_text(tr("Font size (points)"))
        });
        let r = tool(ui, Icon::TextColor, "Text color", on, true, false);
        egui::Popup::menu(&r).show(|ui| {
            for (name, c) in TEXT_COLORS {
                if swatch(ui, c, name) {
                    app.cmd(if info {
                        Cmd::NotesMark(NotesMark::Color(c))
                    } else {
                        Cmd::Object(ObjectOp::TextColor(c))
                    });
                }
            }
        });
    });
    row(ui, |ui| {
        if tool(ui, Icon::FontLarger, "Larger font (Ctrl+Shift+.)", on, false, false).clicked() {
            app.cmd(Cmd::FontSize(1.0));
        }
        if tool(ui, Icon::FontSmaller, "Smaller font (Ctrl+Shift+,)", on, false, false).clicked() {
            app.cmd(Cmd::FontSize(-1.0));
        }
        if tool(ui, Icon::Bold, "Bold (Ctrl+B)", on, false, bold).clicked() {
            app.cmd(style(TextStyle::Bold, NotesMark::Bold));
        }
        if tool(ui, Icon::Italic, "Italic (Ctrl+I)", on, false, italic).clicked() {
            app.cmd(style(TextStyle::Italic, NotesMark::Italic));
        }
        if tool(ui, Icon::Underline, "Underline (Ctrl+U)", on, false, underline).clicked() {
            app.cmd(style(TextStyle::Underline, NotesMark::Underline));
        }
        if tool(ui, Icon::Superscript, "Superscript (Ctrl+Shift+=)", info, false, false).clicked() {
            app.cmd(Cmd::NotesMark(NotesMark::Superscript));
        }
        if tool(ui, Icon::Subscript, "Subscript (Ctrl+=)", info, false, false).clicked() {
            app.cmd(Cmd::NotesMark(NotesMark::Subscript));
        }
        let r = tool(ui, Icon::AlignLeft, "Alignment of the text objects", objects, true, false);
        egui::Popup::menu(&r).show(|ui| {
            for (label, a) in [
                ("Left", TextAlign::Left),
                ("Center", TextAlign::Center),
                ("Right", TextAlign::Right),
            ] {
                if item(ui, (a == TextAlign::Left).then_some(Icon::AlignLeft), label, "", true) {
                    app.cmd(Cmd::Object(ObjectOp::TextAlign(a)));
                }
            }
        });
    });
}

/// Typeface of the graph or of the notes.
fn font_combo(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let id = st.sheet;
    let graph_font = id
        .filter(|_| st.is(SheetKind::Graph))
        .and_then(|i| app.session.project.sheet(i))
        .and_then(|s| s.as_graph())
        .map(|g| g.font_family.clone());
    let notes_font = id
        .filter(|_| st.is(SheetKind::Info))
        .and_then(|i| app.session.project.sheet(i))
        .and_then(|s| s.as_info())
        .map(|i| i.format.font);
    let current = if st.is(SheetKind::Info) {
        notes_font.map(|f| {
            if f == NotesFont::Monospace { "Courier New".to_string() } else { "Arial".to_string() }
        })
    } else {
        graph_font
    };
    let label = current.as_deref().unwrap_or("");
    ui.add_enabled_ui(current.is_some(), |ui| {
        crate::theme::combo_box("ribbon_font")
            .width(120.0)
            .selected_text(label)
            .show_ui(ui, |ui| {
                let choices: &[&str] = if st.is(SheetKind::Info) {
                    &["Arial", "Courier New"]
                } else {
                    variance_engine::render::metrics::GRAPH_FONTS
                };
                for &name in choices {
                    if ui.selectable_label(label == name, name).clicked() {
                        set_font(app, st, name);
                    }
                }
            })
            .response
            .on_hover_text(tr(if st.is(SheetKind::Info) {
                "Typeface of the notes"
            } else {
                "Typeface of the whole graph"
            }))
    });
}

/// Applies the chosen typeface to the active graph or notes sheet.
fn set_font(app: &mut App, st: &State, family: &str) {
    let Some(id) = st.sheet else { return };
    let r = match st.kind {
        Some(SheetKind::Graph) => app.session.edit_graph(id, "Graph font", |g| {
            g.font_family = family.to_string();
        }),
        Some(SheetKind::Info) => app.session.edit_info_once(id, "Notes font", |i| {
            i.format.font = if variance_engine::render::metrics::is_monospace(family) {
                NotesFont::Monospace
            } else {
                NotesFont::Proportional
            };
        }),
        _ => Ok(()),
    };
    if let Err(e) = r {
        app.status(e.to_string());
    }
}

/// Applies the chosen font size to the active notes sheet or selected text objects.
fn set_size(app: &mut App, st: &State, size: f32) {
    match (st.kind, st.sheet) {
        (Some(SheetKind::Info), Some(id)) => {
            if let Err(e) =
                app.session.edit_info_once(id, "Notes font size", |i| i.format.size = size)
            {
                app.status(e.to_string());
            }
        }
        _ => app.cmd(Cmd::Object(ObjectOp::SetFontSize(size))),
    }
}

/// Send/share controls inside the Output group (e-mail, copy sheet, PowerPoint, Word).
pub(super) fn send(ui: &mut egui::Ui, app: &mut App, st: &State) {
    let has = st.sheet.is_some();
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            let r =
                tool(ui, Icon::Mail, "Send the sheet or the project by e-mail", true, true, false);
            egui::Popup::menu(&r).show(|ui| {
                if item(ui, Some(Icon::Mail), "Send the Sheet (PDF) by E-mail…", "", has) {
                    app.cmd(Cmd::MailSheet);
                }
                if item(ui, Some(Icon::Mail), "Send the Project by E-mail…", "", true) {
                    app.cmd(Cmd::MailProject);
                }
            });
            if tool(ui, Icon::PowerPoint, "Export to PowerPoint (Ctrl+Shift+P)", has, false, false)
                .clicked()
            {
                app.cmd(Cmd::SendToPowerPoint);
            }
        });
        ui.vertical(|ui| {
            if tool(
                ui,
                Icon::Copy,
                "Copy the sheet: a graph as a picture (PNG, 300 dpi), a table as text",
                has,
                false,
                false,
            )
            .clicked()
            {
                app.cmd(Cmd::CopySheet);
            }
            if tool(ui, Icon::Word, "Export to Word (Ctrl+Shift+W)", has, false, false).clicked() {
                app.cmd(Cmd::SendToWord);
            }
        });
    });
}
