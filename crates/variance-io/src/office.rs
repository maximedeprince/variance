//! Word (.docx) and PowerPoint (.pptx) documents made of graphs (pictures), tables and
//! formatted notes: the "Export to Word" and "Export to PowerPoint" commands. The packages are
//! minimal but complete Office Open XML documents, readable by Microsoft Office,
//! LibreOffice and Google Docs.

use crate::{IoError, IoResult};
use std::io::{Cursor, Write};
use variance_core::info::NotesFormat;
use variance_core::markup::{self, RunStyle, Script};
use variance_core::style::Color;
use zip::write::SimpleFileOptions;

/// Paper size for Word (`.docx`) exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OfficePaper {
    /// ISO A4 (210 × 297 mm).
    #[default]
    A4,
    /// US Letter (8.5 × 11 in).
    Letter,
}

impl OfficePaper {
    /// Portrait dimensions `(width_twips, height_twips)` at 1440 twips/inch.
    fn twips(self) -> (u32, u32) {
        match self {
            OfficePaper::A4 => (11_906, 16_838),
            OfficePaper::Letter => (12_240, 15_840),
        }
    }
}

/// Options controlling Word (`.docx`) document layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DocxOptions {
    /// Page size.
    pub paper: OfficePaper,
    /// Landscape page orientation.
    pub landscape: bool,
    /// Write a bold sheet title above each item.
    pub include_titles: bool,
    /// Insert a page break between consecutive items.
    pub page_break_between: bool,
    /// Maximum picture width as a percentage of the usable text column (`25..=100`).
    pub picture_width_pct: f32,
}

impl Default for DocxOptions {
    fn default() -> Self {
        Self {
            paper: OfficePaper::A4,
            landscape: false,
            include_titles: true,
            page_break_between: false,
            picture_width_pct: 100.0,
        }
    }
}

/// Slide aspect ratio for PowerPoint (`.pptx`) exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SlideRatio {
    /// Widescreen 16:9 (13.33 × 7.5 in).
    #[default]
    Widescreen16x9,
    /// Standard 4:3 (10 × 7.5 in).
    Standard4x3,
}

impl SlideRatio {
    /// Slide `(width_emu, height_emu)`.
    fn emu(self) -> (f64, f64) {
        match self {
            SlideRatio::Widescreen16x9 => (12_192_000.0, 6_858_000.0),
            SlideRatio::Standard4x3 => (9_144_000.0, 6_858_000.0),
        }
    }
}

/// Options controlling PowerPoint (`.pptx`) presentation layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PptxOptions {
    /// Slide aspect ratio.
    pub ratio: SlideRatio,
    /// Write a title text box at the top of each slide.
    pub include_titles: bool,
    /// Maximum body rows placed on one table slide.
    pub rows_per_slide: usize,
}

impl Default for PptxOptions {
    fn default() -> Self {
        Self { ratio: SlideRatio::Widescreen16x9, include_titles: true, rows_per_slide: 16 }
    }
}

/// Something placed in an Office document.
#[derive(Debug, Clone)]
pub enum OfficeItem {
    /// A picture (PNG) with its natural size in points.
    Picture {
        /// Caption written above the picture.
        title: String,
        /// PNG bytes.
        png: Vec<u8>,
        /// Width in points.
        width_pt: f32,
        /// Height in points.
        height_pt: f32,
    },
    /// A vector picture (EMF) with its natural size in points.
    EmfPicture {
        /// Caption written above the picture.
        title: String,
        /// Enhanced Metafile bytes.
        emf: Vec<u8>,
        /// Width in points.
        width_pt: f32,
        /// Height in points.
        height_pt: f32,
    },
    /// A table of text cells (first row = header).
    Table {
        /// Caption written above the table.
        title: String,
        /// Rows of cells.
        rows: Vec<Vec<String>>,
    },
    /// Notes of an info sheet: text with its light markup and its format.
    Notes {
        /// Caption written above the notes.
        title: String,
        /// Notes (markup of [`variance_core::markup`]).
        text: String,
        /// Character and paragraph format.
        format: NotesFormat,
    },
}

/// Color of web links.
const LINK_COLOR: Color = Color::rgb(0x05, 0x63, 0xC1);

/// Six-digit uppercase RGB hex string for Open XML color attributes.
fn hex(c: Color) -> String {
    format!("{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

/// Visible runs of marked-up notes, split into paragraphs at line breaks.
fn paragraphs(text: &str) -> Vec<Vec<(String, RunStyle)>> {
    let mut paras: Vec<Vec<(String, RunStyle)>> = vec![Vec::new()];
    for (run, style) in markup::runs(text) {
        for (k, part) in run.split('\n').enumerate() {
            if k > 0 {
                paras.push(Vec::new());
            }
            let part = part.trim_end_matches('\r');
            if !part.is_empty()
                && let Some(p) = paras.last_mut()
            {
                p.push((part.to_string(), style));
            }
        }
    }
    paras
}

/// English Metric Units per point.
const EMU: f64 = 12_700.0;

/// Escapes XML special characters and strips invalid control characters (keeping tabs).
fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\t')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// DrawingML XML namespace.
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
/// Office Open XML relationships namespace.
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
/// PresentationML XML namespace.
const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
/// Base URI for Office Open XML relationship types.
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
/// XML declaration written at the top of every package part.
const XML_HEAD: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// One Open XML relationship entry: `(id, type_suffix, target)`.
type Rel = (String, &'static str, String);

/// Open XML zip package being assembled in memory.
struct Package {
    zip: zip::ZipWriter<Cursor<Vec<u8>>>,
}

impl Package {
    /// Creates an empty package.
    fn new() -> Self {
        Self { zip: zip::ZipWriter::new(Cursor::new(Vec::new())) }
    }

    /// Writes a deflated part into the archive.
    fn file(&mut self, name: &str, data: &[u8]) -> IoResult<()> {
        let opts =
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        self.zip.start_file(name, opts).map_err(|e| IoError::Format(e.to_string()))?;
        self.zip.write_all(data)?;
        Ok(())
    }

    /// Finalizes the zip archive and returns its bytes.
    fn finish(self) -> IoResult<Vec<u8>> {
        Ok(self.zip.finish().map_err(|e| IoError::Format(e.to_string()))?.into_inner())
    }
}

/// Builds a `.rels` XML part from a slice of relationships.
fn relationships(rels: &[Rel]) -> String {
    let mut s = format!(
        "{XML_HEAD}<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">"
    );
    for (id, kind, target) in rels {
        let mode = if *kind == "hyperlink" { " TargetMode=\"External\"" } else { "" };
        s.push_str(&format!(
            "<Relationship Id=\"{id}\" Type=\"{REL}/{kind}\" Target=\"{}\"{mode}/>",
            esc(target)
        ));
    }
    s.push_str("</Relationships>");
    s
}

// ================================================================ Word

/// A run of formatted notes in WordprocessingML.
fn docx_run(text: &str, style: &RunStyle, f: &NotesFormat) -> String {
    let family = if style.mono { "Courier New" } else { f.font.family() };
    let mut rpr =
        format!("<w:rFonts w:ascii=\"{family}\" w:hAnsi=\"{family}\" w:cs=\"{family}\"/>");
    if style.bold || f.bold {
        rpr.push_str("<w:b/>");
    }
    if style.italic || f.italic {
        rpr.push_str("<w:i/>");
    }
    let color = if style.link { LINK_COLOR } else { style.color.unwrap_or(f.color) };
    rpr.push_str(&format!("<w:color w:val=\"{}\"/>", hex(color)));
    rpr.push_str(&format!(
        "<w:sz w:val=\"{}\"/>",
        (style.size.unwrap_or(f.size) * 2.0).round() as i64
    ));
    if style.underline || style.link {
        rpr.push_str("<w:u w:val=\"single\"/>");
    }
    match style.script {
        Script::Super => rpr.push_str("<w:vertAlign w:val=\"superscript\"/>"),
        Script::Sub => rpr.push_str("<w:vertAlign w:val=\"subscript\"/>"),
        Script::Normal => {}
    }
    let mut content = String::new();
    for (k, part) in text.split('\t').enumerate() {
        if k > 0 {
            content.push_str("<w:tab/>");
        }
        if !part.is_empty() {
            content.push_str(&format!("<w:t xml:space=\"preserve\">{}</w:t>", esc(part)));
        }
    }
    format!("<w:r><w:rPr>{rpr}</w:rPr>{content}</w:r>")
}

/// Bold caption paragraph written above a Word item (empty when `title` is empty).
fn docx_caption(title: &str) -> String {
    if title.is_empty() {
        String::new()
    } else {
        format!(
            "<w:p><w:r><w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
            esc(title)
        )
    }
}

/// Accumulates the body XML, relationships and media parts of a Word document.
struct DocxBuilder<'a> {
    body: String,
    rels: Vec<Rel>,
    pictures: Vec<(String, &'a [u8])>,
    opts: DocxOptions,
    has_emf: bool,
}

impl<'a> DocxBuilder<'a> {
    /// Page `(width_twips, height_twips)` accounting for orientation.
    fn page_twips(&self) -> (u32, u32) {
        let (w, h) = self.opts.paper.twips();
        if self.opts.landscape { (h, w) } else { (w, h) }
    }

    /// Usable text column width in twips (with 2 cm = 1134 twips margins).
    fn text_width_twips(&self) -> u32 {
        self.page_twips().0.saturating_sub(2 * 1134)
    }

    /// Appends a PNG or vector EMF picture scaled to fit the text column.
    fn add_picture(
        &mut self,
        id: usize,
        title: &str,
        bytes: &'a [u8],
        ext: &str,
        width_pt: f32,
        height_pt: f32,
    ) {
        let max_w = (self.text_width_twips() as f32 / 20.0)
            * (self.opts.picture_width_pct.clamp(25.0, 100.0) / 100.0);
        let s = (max_w / width_pt.max(1.0)).min(1.0);
        let (cx, cy) = ((width_pt * s) as f64 * EMU, (height_pt * s) as f64 * EMU);
        let (cx, cy) = (cx.round() as u64, cy.round() as u64);
        let rid = format!("rId{}", self.rels.len() + 1);
        let name = format!("media/image{}.{ext}", self.pictures.len() + 1);
        if ext == "emf" {
            self.has_emf = true;
        }
        self.rels.push((rid.clone(), "image", name.clone()));
        self.pictures.push((format!("word/{name}"), bytes));
        if self.opts.include_titles {
            self.body.push_str(&docx_caption(title));
        }
        self.body.push_str(&format!(
            "<w:p><w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{id}\" name=\"Graph {id}\"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect=\"1\"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"image{id}.{ext}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"
        ));
    }

    /// Appends a bordered table with a bold header row.
    fn add_table(&mut self, title: &str, rows: &[Vec<String>]) {
        if self.opts.include_titles {
            self.body.push_str(&docx_caption(title));
        }
        let ncols = rows.iter().map(Vec::len).max().unwrap_or(0).max(1);
        let col_w = self.text_width_twips() as usize / ncols;
        let border = |side: &str| {
            format!("<w:{side} w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"808080\"/>")
        };
        self.body.push_str("<w:tbl><w:tblPr><w:tblW w:w=\"0\" w:type=\"auto\"/><w:tblBorders>");
        for side in ["top", "left", "bottom", "right", "insideH", "insideV"] {
            self.body.push_str(&border(side));
        }
        self.body.push_str("</w:tblBorders></w:tblPr><w:tblGrid>");
        for _ in 0..ncols {
            self.body.push_str(&format!("<w:gridCol w:w=\"{col_w}\"/>"));
        }
        self.body.push_str("</w:tblGrid>");
        for (r, row) in rows.iter().enumerate() {
            self.body.push_str("<w:tr>");
            for c in 0..ncols {
                let text = row.get(c).map_or("", String::as_str);
                let bold = if r == 0 {
                    "<w:rPr><w:b/><w:sz w:val=\"18\"/></w:rPr>"
                } else {
                    "<w:rPr><w:sz w:val=\"18\"/></w:rPr>"
                };
                self.body.push_str(&format!(
                    "<w:tc><w:tcPr><w:tcW w:w=\"{col_w}\" w:type=\"dxa\"/></w:tcPr><w:p><w:r>{bold}<w:t xml:space=\"preserve\">{}</w:t></w:r></w:p></w:tc>",
                    esc(text)
                ));
            }
            self.body.push_str("</w:tr>");
        }
        self.body.push_str("</w:tbl><w:p/>");
    }

    /// Appends formatted notes paragraphs and records external hyperlink relationships.
    fn add_notes(&mut self, title: &str, text: &str, format: &NotesFormat) {
        if self.opts.include_titles {
            self.body.push_str(&docx_caption(title));
        }
        let twips = |inches: f32| (inches * 1440.0).round() as i64;
        let step = twips(format.tab_spacing).max(72);
        let limit = i64::from(self.text_width_twips());
        let mut tabs = String::new();
        let mut pos = step;
        while pos < limit {
            tabs.push_str(&format!("<w:tab w:val=\"left\" w:pos=\"{pos}\"/>"));
            pos += step;
        }
        let ppr = format!(
            "<w:pPr><w:tabs>{tabs}</w:tabs><w:spacing w:after=\"0\" w:line=\"{}\" w:lineRule=\"auto\"/><w:ind w:left=\"{}\" w:right=\"{}\" w:firstLine=\"{}\"/></w:pPr>",
            (240.0 * format.line_spacing).round() as i64,
            twips(format.left_indent),
            twips(format.right_indent),
            twips(format.paragraph_indent)
        );
        for para in paragraphs(text) {
            self.body.push_str("<w:p>");
            self.body.push_str(&ppr);
            for (run, style) in &para {
                let r = docx_run(run, style, format);
                if style.link {
                    let rid = format!("rId{}", self.rels.len() + 1);
                    self.rels.push((rid.clone(), "hyperlink", markup::link_target(run)));
                    self.body.push_str(&format!("<w:hyperlink r:id=\"{rid}\">{r}</w:hyperlink>"));
                } else {
                    self.body.push_str(&r);
                }
            }
            self.body.push_str("</w:p>");
        }
        self.body.push_str("<w:p/>");
    }

    /// Packages the accumulated Word parts into a `.docx` archive.
    fn finish(self) -> IoResult<Vec<u8>> {
        let (pw, ph) = self.page_twips();
        let orient = if self.opts.landscape { " w:orient=\"landscape\"" } else { "" };
        let document = format!(
            "{XML_HEAD}<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"{NS_R}\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"{NS_A}\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:body>{}<w:sectPr><w:pgSz w:w=\"{pw}\" w:h=\"{ph}\"{orient}/><w:pgMar w:top=\"1134\" w:right=\"1134\" w:bottom=\"1134\" w:left=\"1134\" w:header=\"709\" w:footer=\"709\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>",
            self.body
        );
        let emf_type = if self.has_emf {
            "<Default Extension=\"emf\" ContentType=\"image/x-emf\"/>"
        } else {
            ""
        };
        let types = format!(
            "{XML_HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/>{emf_type}<Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/></Types>"
        );
        let mut pkg = Package::new();
        pkg.file("[Content_Types].xml", types.as_bytes())?;
        pkg.file(
            "_rels/.rels",
            relationships(&[("rId1".into(), "officeDocument", "word/document.xml".into())])
                .as_bytes(),
        )?;
        pkg.file("word/document.xml", document.as_bytes())?;
        pkg.file("word/_rels/document.xml.rels", relationships(&self.rels).as_bytes())?;
        for (name, data) in self.pictures {
            pkg.file(&name, data)?;
        }
        pkg.finish()
    }
}

/// Word document with default A4 portrait options: one caption and one picture, table or block
/// of notes per item.
///
/// # Errors
///
/// [`IoError::Io`] or [`IoError::Format`] if writing the zip package fails.
pub fn docx(items: &[OfficeItem]) -> IoResult<Vec<u8>> {
    docx_with(items, &DocxOptions::default())
}

/// Word document with explicit paper, orientation, caption, page-break, and picture-width options.
///
/// # Errors
///
/// [`IoError::Io`] or [`IoError::Format`] if writing the zip package fails.
pub fn docx_with(items: &[OfficeItem], opts: &DocxOptions) -> IoResult<Vec<u8>> {
    let mut doc = DocxBuilder {
        body: String::new(),
        rels: Vec::new(),
        pictures: Vec::new(),
        opts: *opts,
        has_emf: false,
    };
    for (k, item) in items.iter().enumerate() {
        if k > 0 && opts.page_break_between {
            doc.body.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
        }
        match item {
            OfficeItem::Picture { title, png, width_pt, height_pt } => {
                doc.add_picture(k + 1, title, png, "png", *width_pt, *height_pt);
            }
            OfficeItem::EmfPicture { title, emf, width_pt, height_pt } => {
                doc.add_picture(k + 1, title, emf, "emf", *width_pt, *height_pt);
            }
            OfficeItem::Table { title, rows } => doc.add_table(title, rows),
            OfficeItem::Notes { title, text, format } => doc.add_notes(title, text, format),
        }
    }
    doc.finish()
}

// ================================================================ PowerPoint

/// Top coordinate of slide body content below the title box, in EMU.
const SLIDE_TOP: f64 = 914_400.0;

/// Minimal DrawingML theme shared by all slides of a presentation.
const THEME: &str = r#"<a:theme xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" name="Variance"><a:themeElements><a:clrScheme name="Variance"><a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1><a:lt1><a:sysClr val="window" lastClr="FFFFFF"/></a:lt1><a:dk2><a:srgbClr val="1F3864"/></a:dk2><a:lt2><a:srgbClr val="E7E6E6"/></a:lt2><a:accent1><a:srgbClr val="2060B0"/></a:accent1><a:accent2><a:srgbClr val="D62728"/></a:accent2><a:accent3><a:srgbClr val="2CA02C"/></a:accent3><a:accent4><a:srgbClr val="FF7F0E"/></a:accent4><a:accent5><a:srgbClr val="9467BD"/></a:accent5><a:accent6><a:srgbClr val="8C564B"/></a:accent6><a:hlink><a:srgbClr val="0563C1"/></a:hlink><a:folHlink><a:srgbClr val="954F72"/></a:folHlink></a:clrScheme><a:fontScheme name="Variance"><a:majorFont><a:latin typeface="Arial"/><a:ea typeface=""/><a:cs typeface=""/></a:majorFont><a:minorFont><a:latin typeface="Arial"/><a:ea typeface=""/><a:cs typeface=""/></a:minorFont></a:fontScheme><a:fmtScheme name="Variance"><a:fillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:fillStyleLst><a:lnStyleLst><a:ln w="9525"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="25400"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln><a:ln w="38100"><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:ln></a:lnStyleLst><a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst><a:bgFillStyleLst><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill><a:solidFill><a:schemeClr val="phClr"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme></a:themeElements></a:theme>"#;

/// Boilerplate root group shape properties of a slide shape tree.
fn empty_tree() -> &'static str {
    "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>"
}

/// Slide title text box (empty when `title` is empty).
fn title_box(title: &str, slide_w: f64) -> String {
    if title.is_empty() {
        return String::new();
    }
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Title\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"457200\" y=\"228600\"/><a:ext cx=\"{}\" cy=\"548640\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr wrap=\"square\"/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"2400\" b=\"1\"/><a:t>{}</a:t></a:r></a:p></p:txBody></p:sp>",
        (slide_w - 914_400.0) as u64,
        esc(title)
    )
}

/// A run of formatted notes in DrawingML. `link` is the relationship of a web link.
fn pptx_run(text: &str, style: &RunStyle, f: &NotesFormat, link: Option<&str>) -> String {
    let mut attrs =
        format!(" lang=\"en-US\" sz=\"{}\"", (style.size.unwrap_or(f.size) * 100.0).round() as i64);
    if style.bold || f.bold {
        attrs.push_str(" b=\"1\"");
    }
    if style.italic || f.italic {
        attrs.push_str(" i=\"1\"");
    }
    if style.underline || style.link {
        attrs.push_str(" u=\"sng\"");
    }
    match style.script {
        Script::Super => attrs.push_str(" baseline=\"30000\""),
        Script::Sub => attrs.push_str(" baseline=\"-25000\""),
        Script::Normal => {}
    }
    let color = if style.link { LINK_COLOR } else { style.color.unwrap_or(f.color) };
    let family = if style.mono { "Courier New" } else { f.font.family() };
    let click = link.map(|rid| format!("<a:hlinkClick r:id=\"{rid}\"/>")).unwrap_or_default();
    format!(
        "<a:r><a:rPr{attrs}><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill><a:latin typeface=\"{family}\"/>{click}</a:rPr><a:t>{}</a:t></a:r>",
        hex(color),
        esc(text)
    )
}

/// One slide's shape XML and extra relationships (images or hyperlinks).
struct Slide {
    content: String,
    rels: Vec<Rel>,
}

/// Groups note paragraphs into slide-sized chunks using an estimate of wrapped line counts.
fn chunk_notes_paragraphs<'p>(
    paras: &'p [Vec<(String, RunStyle)>],
    format: &NotesFormat,
    slide_w: f64,
    avail: f64,
) -> Vec<Vec<&'p Vec<(String, RunStyle)>>> {
    let size = format.size.max(4.0);
    let line_h = size * 1.2 * format.line_spacing.max(0.5);
    let width_pt =
        ((slide_w - 914_400.0) / EMU) as f32 - 72.0 * (format.left_indent + format.right_indent);
    let per_line = (width_pt / (0.5 * size)).max(10.0);
    let lines_per_slide = ((avail / EMU) as f32 / line_h).floor().max(1.0) as usize;
    let mut chunks: Vec<Vec<&Vec<(String, RunStyle)>>> = vec![Vec::new()];
    let mut used = 0;
    for p in paras {
        let len: usize = p.iter().map(|(t, _)| t.chars().count()).sum();
        let lines = if format.wrap { ((len as f32 / per_line).ceil() as usize).max(1) } else { 1 };
        if used + lines > lines_per_slide && chunks.last().is_some_and(|c| !c.is_empty()) {
            chunks.push(Vec::new());
            used = 0;
        }
        if let Some(c) = chunks.last_mut() {
            c.push(p);
        }
        used += lines;
    }
    chunks
}

/// Accumulates slides and embedded media for a PowerPoint presentation.
struct PptxBuilder<'a> {
    slides: Vec<Slide>,
    media: Vec<(String, &'a [u8])>,
    opts: PptxOptions,
    has_emf: bool,
}

impl<'a> PptxBuilder<'a> {
    /// Current slide `(width_emu, height_emu)`.
    fn slide_dims(&self) -> (f64, f64) {
        self.opts.ratio.emu()
    }

    /// Top Y coordinate for slide body content (smaller when titles are suppressed).
    fn body_top(&self) -> f64 {
        if self.opts.include_titles { SLIDE_TOP } else { 457_200.0 }
    }

    /// Adds one slide containing a centered, aspect-preserving PNG or EMF picture.
    fn add_picture(
        &mut self,
        title: &str,
        bytes: &'a [u8],
        ext: &str,
        width_pt: f32,
        height_pt: f32,
    ) {
        let (slide_w, slide_h) = self.slide_dims();
        let top = self.body_top();
        let (w, h) = (width_pt as f64 * EMU, height_pt as f64 * EMU);
        let (aw, ah) = (slide_w - 914_400.0, slide_h - top - 457_200.0);
        let s = (aw / w).min(ah / h);
        let (cw, ch) = (w * s, h * s);
        let (x, y) = ((slide_w - cw) / 2.0, top + (ah - ch) / 2.0);
        let name = format!("image{}.{ext}", self.media.len() + 1);
        if ext == "emf" {
            self.has_emf = true;
        }
        self.media.push((format!("ppt/media/{name}"), bytes));
        let xml = format!(
            "<p:pic><p:nvPicPr><p:cNvPr id=\"3\" name=\"Graph\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"rId2\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"{}\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>",
            x.round() as u64,
            y.round() as u64,
            cw.round() as u64,
            ch.round() as u64
        );
        let heading =
            if self.opts.include_titles { title_box(title, slide_w) } else { String::new() };
        self.slides.push(Slide {
            content: format!("{heading}{xml}"),
            rels: vec![("rId2".into(), "image", format!("../media/{name}"))],
        });
    }

    /// Adds one or more slides for a table, repeating the header row on every slide.
    fn add_table(&mut self, title: &str, rows: &[Vec<String>]) {
        let Some(header) = rows.first() else { return };
        let (slide_w, _) = self.slide_dims();
        let top = self.body_top();
        let per_slide = self.opts.rows_per_slide.max(1);
        let ncols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let body: Vec<&Vec<String>> = rows.iter().skip(1).collect();
        let chunks: Vec<&[&Vec<String>]> =
            if body.is_empty() { vec![&[][..]] } else { body.chunks(per_slide).collect() };
        let n = chunks.len();
        for (k, chunk) in chunks.into_iter().enumerate() {
            let row_h = 300_000u64;
            let col_w = ((slide_w - 914_400.0) / ncols as f64) as u64;
            let mut tbl = String::from("<a:tbl><a:tblPr firstRow=\"1\" bandRow=\"1\"/><a:tblGrid>");
            for _ in 0..ncols {
                tbl.push_str(&format!("<a:gridCol w=\"{col_w}\"/>"));
            }
            tbl.push_str("</a:tblGrid>");
            for (r, row) in std::iter::once(header).chain(chunk.iter().copied()).enumerate() {
                tbl.push_str(&format!("<a:tr h=\"{row_h}\">"));
                for c in 0..ncols {
                    let text = row.get(c).map_or("", String::as_str);
                    let b = if r == 0 { " b=\"1\"" } else { "" };
                    tbl.push_str(&format!(
                        "<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"1100\"{b}/><a:t>{}</a:t></a:r></a:p></a:txBody><a:tcPr/></a:tc>",
                        esc(text)
                    ));
                }
                tbl.push_str("</a:tr>");
            }
            tbl.push_str("</a:tbl>");
            let height = row_h * (chunk.len() as u64 + 1);
            let frame = format!(
                "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"3\" name=\"Table\"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/></p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr><p:xfrm><a:off x=\"457200\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{height}\"/></p:xfrm><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\">{tbl}</a:graphicData></a:graphic></p:graphicFrame>",
                top as u64,
                col_w * ncols as u64
            );
            let t = if n > 1 { format!("{title} ({}/{n})", k + 1) } else { title.to_string() };
            let heading =
                if self.opts.include_titles { title_box(&t, slide_w) } else { String::new() };
            self.slides.push(Slide { content: format!("{heading}{frame}"), rels: Vec::new() });
        }
    }

    /// Adds one or more slides of formatted notes, keeping hyperlinks and indentation.
    fn add_notes(&mut self, title: &str, text: &str, format: &NotesFormat) {
        let (slide_w, slide_h) = self.slide_dims();
        let top = self.body_top();
        let paras = paragraphs(text);
        let size = format.size.max(4.0);
        let avail = slide_h - top - 457_200.0;
        let chunks = chunk_notes_paragraphs(&paras, format, slide_w, avail);
        let emu = |inches: f32| (inches as f64 * 914_400.0).round() as i64;
        let n = chunks.len();
        for (k, chunk) in chunks.into_iter().enumerate() {
            let mut rels: Vec<Rel> = Vec::new();
            let ppr = format!(
                "<a:pPr marL=\"{}\" marR=\"{}\" indent=\"{}\" defTabSz=\"{}\"><a:lnSpc><a:spcPct val=\"{}\"/></a:lnSpc></a:pPr>",
                emu(format.left_indent),
                emu(format.right_indent),
                emu(format.paragraph_indent),
                emu(format.tab_spacing),
                (format.line_spacing * 100_000.0).round() as i64
            );
            let mut body = String::new();
            for p in chunk {
                body.push_str("<a:p>");
                body.push_str(&ppr);
                for (run, style) in p {
                    let rid = style.link.then(|| {
                        let rid = format!("rId{}", rels.len() + 2);
                        rels.push((rid.clone(), "hyperlink", markup::link_target(run)));
                        rid
                    });
                    body.push_str(&pptx_run(run, style, format, rid.as_deref()));
                }
                body.push_str(&format!(
                    "<a:endParaRPr lang=\"en-US\" sz=\"{}\"/></a:p>",
                    (size * 100.0).round() as i64
                ));
            }
            let wrap = if format.wrap { "square" } else { "none" };
            let shape = format!(
                "<p:sp><p:nvSpPr><p:cNvPr id=\"3\" name=\"Notes\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr><p:spPr><a:xfrm><a:off x=\"457200\" y=\"{}\"/><a:ext cx=\"{}\" cy=\"{}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr><p:txBody><a:bodyPr wrap=\"{wrap}\" lIns=\"0\" rIns=\"0\"/><a:lstStyle/>{body}</p:txBody></p:sp>",
                top as u64,
                (slide_w - 914_400.0) as u64,
                avail as u64
            );
            let t = if n > 1 { format!("{title} ({}/{n})", k + 1) } else { title.to_string() };
            let heading =
                if self.opts.include_titles { title_box(&t, slide_w) } else { String::new() };
            self.slides.push(Slide { content: format!("{heading}{shape}"), rels });
        }
    }

    /// Packages the slides, master, layout, theme and media into a `.pptx` archive.
    fn finish(self) -> IoResult<Vec<u8>> {
        let (slide_w, slide_h) = self.slide_dims();
        let mut pkg = Package::new();
        let emf_type = if self.has_emf {
            "<Default Extension=\"emf\" ContentType=\"image/x-emf\"/>"
        } else {
            ""
        };
        let mut types = format!(
            "{XML_HEAD}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Default Extension=\"png\" ContentType=\"image/png\"/>{emf_type}<Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/><Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml\"/><Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml\"/><Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>"
        );
        for i in 1..=self.slides.len() {
            types.push_str(&format!("<Override PartName=\"/ppt/slides/slide{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>"));
        }
        types.push_str("</Types>");
        pkg.file("[Content_Types].xml", types.as_bytes())?;
        pkg.file(
            "_rels/.rels",
            relationships(&[("rId1".into(), "officeDocument", "ppt/presentation.xml".into())])
                .as_bytes(),
        )?;
        let mut pres_rels: Vec<Rel> = vec![
            ("rId1".into(), "slideMaster", "slideMasters/slideMaster1.xml".into()),
            ("rId2".into(), "theme", "theme/theme1.xml".into()),
        ];
        let mut ids = String::new();
        for i in 0..self.slides.len() {
            let rid = format!("rId{}", i + 3);
            ids.push_str(&format!("<p:sldId id=\"{}\" r:id=\"{rid}\"/>", 256 + i));
            pres_rels.push((rid, "slide", format!("slides/slide{}.xml", i + 1)));
        }
        let id_list =
            if ids.is_empty() { String::new() } else { format!("<p:sldIdLst>{ids}</p:sldIdLst>") };
        let presentation = format!(
            "{XML_HEAD}<p:presentation xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst>{id_list}<p:sldSz cx=\"{}\" cy=\"{}\"/><p:notesSz cx=\"6858000\" cy=\"9144000\"/></p:presentation>",
            slide_w as u64, slide_h as u64
        );
        pkg.file("ppt/presentation.xml", presentation.as_bytes())?;
        pkg.file("ppt/_rels/presentation.xml.rels", relationships(&pres_rels).as_bytes())?;
        let master = format!(
            "{XML_HEAD}<p:sldMaster xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld><p:spTree>{}</p:spTree></p:cSld><p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/><p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst></p:sldMaster>",
            empty_tree()
        );
        pkg.file("ppt/slideMasters/slideMaster1.xml", master.as_bytes())?;
        pkg.file(
            "ppt/slideMasters/_rels/slideMaster1.xml.rels",
            relationships(&[
                ("rId1".into(), "slideLayout", "../slideLayouts/slideLayout1.xml".into()),
                ("rId2".into(), "theme", "../theme/theme1.xml".into()),
            ])
            .as_bytes(),
        )?;
        let layout = format!(
            "{XML_HEAD}<p:sldLayout xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\" type=\"blank\" preserve=\"1\"><p:cSld name=\"Blank\"><p:spTree>{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>",
            empty_tree()
        );
        pkg.file("ppt/slideLayouts/slideLayout1.xml", layout.as_bytes())?;
        pkg.file(
            "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
            relationships(&[(
                "rId1".into(),
                "slideMaster",
                "../slideMasters/slideMaster1.xml".into(),
            )])
            .as_bytes(),
        )?;
        pkg.file("ppt/theme/theme1.xml", format!("{XML_HEAD}{THEME}").as_bytes())?;
        for (i, slide) in self.slides.iter().enumerate() {
            let xml = format!(
                "{XML_HEAD}<p:sld xmlns:a=\"{NS_A}\" xmlns:r=\"{NS_R}\" xmlns:p=\"{NS_P}\"><p:cSld><p:spTree>{}{}</p:spTree></p:cSld><p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>",
                empty_tree(),
                slide.content
            );
            pkg.file(&format!("ppt/slides/slide{}.xml", i + 1), xml.as_bytes())?;
            let mut rels = vec![(
                "rId1".to_string(),
                "slideLayout",
                "../slideLayouts/slideLayout1.xml".to_string(),
            )];
            rels.extend(slide.rels.iter().cloned());
            pkg.file(
                &format!("ppt/slides/_rels/slide{}.xml.rels", i + 1),
                relationships(&rels).as_bytes(),
            )?;
        }
        for (name, data) in self.media {
            pkg.file(&name, data)?;
        }
        pkg.finish()
    }
}

/// PowerPoint presentation with default 16:9 widescreen options: one slide per picture;
/// tables and notes are split over as many slides as needed.
///
/// # Errors
///
/// [`IoError::Io`] or [`IoError::Format`] if writing the zip package fails.
pub fn pptx(items: &[OfficeItem]) -> IoResult<Vec<u8>> {
    pptx_with(items, &PptxOptions::default())
}

/// PowerPoint presentation with explicit slide ratio, title, and pagination options.
///
/// # Errors
///
/// [`IoError::Io`] or [`IoError::Format`] if writing the zip package fails.
pub fn pptx_with(items: &[OfficeItem], opts: &PptxOptions) -> IoResult<Vec<u8>> {
    let mut pres =
        PptxBuilder { slides: Vec::new(), media: Vec::new(), opts: *opts, has_emf: false };
    for item in items {
        match item {
            OfficeItem::Picture { title, png, width_pt, height_pt } => {
                pres.add_picture(title, png, "png", *width_pt, *height_pt);
            }
            OfficeItem::EmfPicture { title, emf, width_pt, height_pt } => {
                pres.add_picture(title, emf, "emf", *width_pt, *height_pt);
            }
            OfficeItem::Table { title, rows } => pres.add_table(title, rows),
            OfficeItem::Notes { title, text, format } => pres.add_notes(title, text, format),
        }
    }
    pres.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn entries(bytes: &[u8]) -> Vec<String> {
        let z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        z.file_names().map(|r| r.unwrap().into_owned()).collect()
    }

    fn read(bytes: &[u8], name: &str) -> String {
        let mut z = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut s = String::new();
        z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
        s
    }

    #[test]
    fn word_and_powerpoint_packages() {
        let items = vec![
            OfficeItem::Picture {
                title: "Dose & response".into(),
                png: vec![0x89, b'P', b'N', b'G'],
                width_pt: 600.0,
                height_pt: 400.0,
            },
            OfficeItem::Table {
                title: "Results".into(),
                rows: (0..40).map(|r| vec![format!("Row {r}"), r.to_string()]).collect(),
            },
        ];
        let docx = docx(&items).unwrap();
        let names = entries(&docx);
        for n in [
            "[Content_Types].xml",
            "_rels/.rels",
            "word/document.xml",
            "word/_rels/document.xml.rels",
            "word/media/image1.png",
        ] {
            assert!(names.iter().any(|x| x == n), "missing {n}");
        }
        let doc = read(&docx, "word/document.xml");
        assert!(doc.contains("Dose &amp; response") && doc.contains("<w:tbl>"));
        // The picture is scaled to the text width (481.9 pt).
        assert!(doc.contains(&format!("cx=\"{}\"", (481.9f64 * 12_700.0).round() as u64)));

        let pptx = pptx(&items).unwrap();
        let names = entries(&pptx);
        // One picture slide and three table slides (39 rows, 16 per slide).
        assert!(names.iter().any(|x| x == "ppt/slides/slide4.xml"));
        assert!(!names.iter().any(|x| x == "ppt/slides/slide5.xml"));
        let pres = read(&pptx, "ppt/presentation.xml");
        assert!(pres.contains("r:id=\"rId6\""));
        assert!(read(&pptx, "[Content_Types].xml").contains("/ppt/slides/slide4.xml"));
    }

    #[test]
    fn notes_keep_their_format_and_links() {
        let format = NotesFormat { left_indent: 0.5, line_spacing: 1.5, ..Default::default() };
        let items = vec![OfficeItem::Notes {
            title: "Notes".into(),
            text: "CO<sub>2</sub> is <b>high</b>\tsee https://example.org\nSecond line".into(),
            format,
        }];
        let doc = read(&docx(&items).unwrap(), "word/document.xml");
        assert!(doc.contains("<w:vertAlign w:val=\"subscript\"/>"));
        assert!(doc.contains("<w:b/>") && doc.contains("<w:tab/>"));
        assert!(doc.contains("w:left=\"720\"") && doc.contains("w:line=\"360\""));
        assert!(doc.contains("<w:hyperlink r:id=\"rId1\">"));
        assert!(!doc.contains("&lt;b&gt;"));
        let rels = read(&docx(&items).unwrap(), "word/_rels/document.xml.rels");
        assert!(rels.contains("Target=\"https://example.org\" TargetMode=\"External\""));
        let pptx = pptx(&items).unwrap();
        let slide = read(&pptx, "ppt/slides/slide1.xml");
        assert!(
            slide.contains("baseline=\"-25000\"")
                && slide.contains("<a:hlinkClick r:id=\"rId2\"/>")
        );
        assert!(
            read(&pptx, "ppt/slides/_rels/slide1.xml.rels").contains("TargetMode=\"External\"")
        );
    }

    #[test]
    fn custom_docx_and_pptx_options_and_emf_pictures() {
        let items = vec![
            OfficeItem::EmfPicture {
                title: "Vector figure".into(),
                emf: vec![0x01, 0x00, 0x00, 0x00],
                width_pt: 400.0,
                height_pt: 300.0,
            },
            OfficeItem::Table {
                title: "Summary".into(),
                rows: (0..12).map(|r| vec![format!("R{r}"), r.to_string()]).collect(),
            },
        ];
        let d_opts = DocxOptions {
            paper: OfficePaper::Letter,
            landscape: true,
            include_titles: false,
            page_break_between: true,
            picture_width_pct: 75.0,
        };
        let d_bytes = docx_with(&items, &d_opts).unwrap();
        assert!(entries(&d_bytes).iter().any(|n| n == "word/media/image1.emf"));
        assert!(read(&d_bytes, "[Content_Types].xml").contains("image/x-emf"));
        let doc = read(&d_bytes, "word/document.xml");
        assert!(doc.contains("w:orient=\"landscape\""));
        assert!(doc.contains("w:br w:type=\"page\""));
        assert!(!doc.contains("Vector figure"));

        let p_opts = PptxOptions {
            ratio: SlideRatio::Standard4x3,
            include_titles: false,
            rows_per_slide: 5,
        };
        let p_bytes = pptx_with(&items, &p_opts).unwrap();
        assert!(entries(&p_bytes).iter().any(|n| n == "ppt/media/image1.emf"));
        assert!(read(&p_bytes, "ppt/presentation.xml").contains("cx=\"9144000\""));
        // 1 EMF slide + 3 table slides (11 body rows at 5 per slide).
        assert!(entries(&p_bytes).iter().any(|n| n == "ppt/slides/slide4.xml"));
        assert!(!read(&p_bytes, "ppt/slides/slide1.xml").contains("Vector figure"));
    }
}
