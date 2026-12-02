use crc32fast::Hasher;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::fs as stdfs;
use std::io::{Read, Write};
use std::path::Path;
use tauri::command;

use super::commands::export_html;
use super::commands::ExportRequest;
use crate::fs::atomic_write;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Minimal pure-Rust ZIP builder supporting uncompressed STORE (needed for EPUB mimetype) and DEFLATE.
struct ZipWriter {
    buf: Vec<u8>,
    central: Vec<u8>,
    count: u16,
}

impl ZipWriter {
    fn new() -> Self {
        Self {
            buf: Vec::new(),
            central: Vec::new(),
            count: 0,
        }
    }

    fn add_entry(&mut self, name: &str, data: &[u8], compress: bool) -> Result<(), String> {
        let mut hasher = Hasher::new();
        hasher.update(data);
        let crc = hasher.finalize();
        let uncompressed_len = data.len() as u32;

        let (method, payload): (u16, Vec<u8>) = if compress {
            let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
            enc.write_all(data).map_err(|e| e.to_string())?;
            (8, enc.finish().map_err(|e| e.to_string())?)
        } else {
            (0, data.to_vec())
        };
        let compressed_len = payload.len() as u32;
        let offset = self.buf.len() as u32;
        let name_bytes = name.as_bytes();
        let name_len = name_bytes.len() as u16;

        // Local file header
        self.buf.extend_from_slice(&0x04034b50u32.to_le_bytes());
        self.buf.extend_from_slice(&20u16.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&method.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&0x5421u16.to_le_bytes());
        self.buf.extend_from_slice(&crc.to_le_bytes());
        self.buf.extend_from_slice(&compressed_len.to_le_bytes());
        self.buf.extend_from_slice(&uncompressed_len.to_le_bytes());
        self.buf.extend_from_slice(&name_len.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(name_bytes);
        self.buf.extend_from_slice(&payload);

        // Central directory header
        self.central.extend_from_slice(&0x02014b50u32.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&20u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&method.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0x5421u16.to_le_bytes());
        self.central.extend_from_slice(&crc.to_le_bytes());
        self.central.extend_from_slice(&compressed_len.to_le_bytes());
        self.central.extend_from_slice(&uncompressed_len.to_le_bytes());
        self.central.extend_from_slice(&name_len.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u16.to_le_bytes());
        self.central.extend_from_slice(&0u32.to_le_bytes());
        self.central.extend_from_slice(&offset.to_le_bytes());
        self.central.extend_from_slice(name_bytes);

        self.count = self.count.saturating_add(1);
        Ok(())
    }

    fn finish(mut self) -> Vec<u8> {
        let cd_offset = self.buf.len() as u32;
        let cd_size = self.central.len() as u32;
        self.buf.extend_from_slice(&self.central);
        self.buf.extend_from_slice(&0x06054b50u32.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf.extend_from_slice(&self.count.to_le_bytes());
        self.buf.extend_from_slice(&self.count.to_le_bytes());
        self.buf.extend_from_slice(&cd_size.to_le_bytes());
        self.buf.extend_from_slice(&cd_offset.to_le_bytes());
        self.buf.extend_from_slice(&0u16.to_le_bytes());
        self.buf
    }
}

/// Read a named entry from a ZIP archive via its End-of-Central-Directory record.
fn read_zip_entry(zip_bytes: &[u8], target_name: &str) -> Result<Vec<u8>, String> {
    let eocd_pos = zip_bytes
        .windows(4)
        .rposition(|w| w == [0x50, 0x4b, 0x05, 0x06])
        .ok_or_else(|| "Invalid ZIP/DOCX archive (missing EOCD)".to_string())?;
    if eocd_pos + 22 > zip_bytes.len() {
        return Err("Truncated ZIP archive".to_string());
    }
    let cd_offset = u32::from_le_bytes(zip_bytes[eocd_pos + 16..eocd_pos + 20].try_into().unwrap()) as usize;
    let total_entries = u16::from_le_bytes(zip_bytes[eocd_pos + 10..eocd_pos + 12].try_into().unwrap()) as usize;

    let mut pos = cd_offset;
    for _ in 0..total_entries {
        if pos + 46 > zip_bytes.len() || &zip_bytes[pos..pos + 4] != b"PK\x01\x02" {
            break;
        }
        let method = u16::from_le_bytes(zip_bytes[pos + 10..pos + 12].try_into().unwrap());
        let comp_size = u32::from_le_bytes(zip_bytes[pos + 20..pos + 24].try_into().unwrap()) as usize;
        let name_len = u16::from_le_bytes(zip_bytes[pos + 28..pos + 30].try_into().unwrap()) as usize;
        let extra_len = u16::from_le_bytes(zip_bytes[pos + 30..pos + 32].try_into().unwrap()) as usize;
        let comment_len = u16::from_le_bytes(zip_bytes[pos + 32..pos + 34].try_into().unwrap()) as usize;
        let local_offset = u32::from_le_bytes(zip_bytes[pos + 42..pos + 46].try_into().unwrap()) as usize;

        let name = std::str::from_utf8(&zip_bytes[pos + 46..pos + 46 + name_len]).unwrap_or("");
        pos += 46 + name_len + extra_len + comment_len;

        if name == target_name {
            if local_offset + 30 > zip_bytes.len() {
                return Err("Corrupt ZIP local header".to_string());
            }
            let l_name_len = u16::from_le_bytes(zip_bytes[local_offset + 26..local_offset + 28].try_into().unwrap()) as usize;
            let l_extra_len = u16::from_le_bytes(zip_bytes[local_offset + 28..local_offset + 30].try_into().unwrap()) as usize;
            let data_start = local_offset + 30 + l_name_len + l_extra_len;
            let data_end = (data_start + comp_size).min(zip_bytes.len());
            let slice = &zip_bytes[data_start..data_end];
            if method == 0 {
                return Ok(slice.to_vec());
            } else if method == 8 {
                let mut dec = DeflateDecoder::new(slice);
                let mut out = Vec::new();
                dec.read_to_end(&mut out).map_err(|e| e.to_string())?;
                return Ok(out);
            } else {
                return Err(format!("Unsupported ZIP compression method: {method}"));
            }
        }
    }
    Err(format!("Entry not found in archive: {target_name}"))
}

fn latex_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str(r"\textbackslash{}"),
            '{' => out.push_str(r"\{"),
            '}' => out.push_str(r"\}"),
            '%' => out.push_str(r"\%"),
            '$' => out.push_str(r"\$"),
            '&' => out.push_str(r"\&"),
            '#' => out.push_str(r"\#"),
            '_' => out.push_str(r"\_"),
            '^' => out.push_str(r"\textasciicircum{}"),
            '~' => out.push_str(r"\textasciitilde{}"),
            _ => out.push(ch),
        }
    }
    out
}

/// Export Markdown to a standalone compilable LaTeX (.tex) document.
#[command]
pub fn export_latex(source: String, output_path: String, title: String) -> Result<(), String> {
    let body_src = super::commands::strip_front_matter(&source);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS);

    let mut tex = format!(
        "\\documentclass[11pt]{{article}}\n\\usepackage[utf8]{{inputenc}}\n\\usepackage{{hyperref}}\n\\usepackage{{listings}}\n\\usepackage[normalem]{{ulem}}\n\\title{{{}}}\n\\begin{{document}}\n\\maketitle\n\n",
        latex_escape(&title)
    );

    let parser = Parser::new_ext(body_src, opts);
    let mut in_code = false;

    for ev in parser {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                let cmd = match level as usize {
                    1 => "\\section{",
                    2 => "\\subsection{",
                    3 => "\\subsubsection{",
                    _ => "\\paragraph{",
                };
                tex.push_str(cmd);
            }
            Event::End(TagEnd::Heading(_)) => tex.push_str("}\n\n"),
            Event::Start(Tag::Paragraph) => {}
            Event::End(TagEnd::Paragraph) => tex.push_str("\n\n"),
            Event::Start(Tag::Strong) => tex.push_str("\\textbf{"),
            Event::End(TagEnd::Strong) => tex.push('}'),
            Event::Start(Tag::Emphasis) => tex.push_str("\\emph{"),
            Event::End(TagEnd::Emphasis) => tex.push('}'),
            Event::Start(Tag::Strikethrough) => tex.push_str("\\sout{"),
            Event::End(TagEnd::Strikethrough) => tex.push('}'),
            Event::Start(Tag::List(None)) => tex.push_str("\\begin{itemize}\n"),
            Event::End(TagEnd::List(false)) => tex.push_str("\\end{itemize}\n\n"),
            Event::Start(Tag::List(Some(_))) => tex.push_str("\\begin{enumerate}\n"),
            Event::End(TagEnd::List(true)) => tex.push_str("\\end{enumerate}\n\n"),
            Event::Start(Tag::Item) => tex.push_str("  \\item "),
            Event::End(TagEnd::Item) => tex.push('\n'),
            Event::Start(Tag::BlockQuote(_)) => tex.push_str("\\begin{quote}\n"),
            Event::End(TagEnd::BlockQuote(_)) => tex.push_str("\\end{quote}\n\n"),
            Event::Start(Tag::CodeBlock(_)) => {
                in_code = true;
                tex.push_str("\\begin{verbatim}\n");
            }
            Event::End(TagEnd::CodeBlock) => {
                in_code = false;
                tex.push_str("\\end{verbatim}\n\n");
            }
            Event::Code(c) => {
                tex.push_str("\\texttt{");
                tex.push_str(&latex_escape(&c));
                tex.push('}');
            }
            Event::Text(t) => {
                if in_code {
                    tex.push_str(&t);
                } else {
                    tex.push_str(&latex_escape(&t));
                }
            }
            Event::SoftBreak => tex.push('\n'),
            Event::HardBreak => tex.push_str("\\\\\n"),
            Event::Rule => tex.push_str("\\noindent\\rule{\\textwidth}{0.4pt}\n\n"),
            _ => {}
        }
    }

    tex.push_str("\\end{document}\n");
    atomic_write(Path::new(&output_path), &tex).map_err(|e| e.to_string())?;
    Ok(())
}

/// Export Markdown to a valid OOXML Microsoft Word (.docx) document.
#[command]
pub async fn export_docx(source: String, output_path: String, title: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let body_src = super::commands::strip_front_matter(&source);
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS);

    let mut body_xml = String::new();
    let mut in_para = false;
    let mut bold = false;
    let mut italic = false;
    let mut code_mode = false;
    let mut heading_level: Option<usize> = None;

    let close_para = |xml: &mut String, flag: &mut bool| {
        if *flag {
            xml.push_str("</w:p>");
            *flag = false;
        }
    };

    for ev in Parser::new_ext(body_src, opts) {
        match ev {
            Event::Start(Tag::Heading { level, .. }) => {
                close_para(&mut body_xml, &mut in_para);
                let lvl = (level as usize).min(6);
                heading_level = Some(lvl);
                in_para = true;
                body_xml.push_str(&format!(r#"<w:p><w:pPr><w:pStyle w:val="Heading{lvl}"/></w:pPr>"#));
            }
            Event::End(TagEnd::Heading(_)) => {
                heading_level = None;
                close_para(&mut body_xml, &mut in_para);
            }
            Event::Start(Tag::Paragraph) | Event::Start(Tag::Item) => {
                if !in_para {
                    in_para = true;
                    body_xml.push_str("<w:p>");
                }
                if matches!(ev, Event::Start(Tag::Item)) {
                    body_xml.push_str(r#"<w:r><w:t xml:space="preserve">• </w:t></w:r>"#);
                }
            }
            Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Item) => {
                close_para(&mut body_xml, &mut in_para);
            }
            Event::Start(Tag::Strong) => bold = true,
            Event::End(TagEnd::Strong) => bold = false,
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Start(Tag::CodeBlock(_)) => {
                close_para(&mut body_xml, &mut in_para);
                code_mode = true;
                in_para = true;
                body_xml.push_str(r#"<w:p><w:pPr><w:shd w:val="clear" w:fill="F3F4F6"/></w:pPr>"#);
            }
            Event::End(TagEnd::CodeBlock) => {
                code_mode = false;
                close_para(&mut body_xml, &mut in_para);
            }
            Event::Code(c) => {
                if !in_para {
                    in_para = true;
                    body_xml.push_str("<w:p>");
                }
                body_xml.push_str(&format!(
                    r#"<w:r><w:rPr><w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/></w:rPr><w:t xml:space="preserve">{}</w:t></w:r>"#,
                    xml_escape(&c)
                ));
            }
            Event::Text(t) => {
                if !in_para {
                    in_para = true;
                    body_xml.push_str("<w:p>");
                }
                let sz = heading_level.map(|l| match l {
                    1 => "<w:sz w:val=\"40\"/>",
                    2 => "<w:sz w:val=\"32\"/>",
                    3 => "<w:sz w:val=\"26\"/>",
                    _ => "<w:sz w:val=\"24\"/>",
                }).unwrap_or("");
                let b_tag = if bold || heading_level.is_some() { "<w:b/>" } else { "" };
                let i_tag = if italic { "<w:i/>" } else { "" };
                let f_tag = if code_mode { r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas"/>"# } else { "" };
                body_xml.push_str(&format!(
                    r#"<w:r><w:rPr>{b_tag}{i_tag}{sz}{f_tag}</w:rPr><w:t xml:space="preserve">{}</w:t></w:r>"#,
                    xml_escape(&t)
                ));
            }
            Event::SoftBreak | Event::HardBreak if in_para => {
                body_xml.push_str("<w:r><w:br/></w:r>");
            }
            _ => {}
        }
    }
    close_para(&mut body_xml, &mut in_para);

    let document_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>{body_xml}<w:sectPr/></w:body>
</w:document>"#
    );

    let content_types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#;

    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#;

    let core_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>{}</dc:title>
  <dc:creator>Tildex</dc:creator>
</cp:coreProperties>"#,
        xml_escape(&title)
    );

    let mut zip = ZipWriter::new();
    zip.add_entry("[Content_Types].xml", content_types.as_bytes(), true)?;
    zip.add_entry("_rels/.rels", rels.as_bytes(), true)?;
    zip.add_entry("word/document.xml", document_xml.as_bytes(), true)?;
    zip.add_entry("docProps/core.xml", core_xml.as_bytes(), true)?;
    stdfs::write(&output_path, zip.finish()).map_err(|e| e.to_string())?;
    Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Export Markdown to a valid EPUB (.epub) e-book archive.
#[command]
pub async fn export_epub(doc_id: String, source: String, output_path: String, title: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let body = super::commands::render_html_body(doc_id, source)?;
    let escaped_title = xml_escape(&title);

    let xhtml = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" lang="en">
<head>
  <meta charset="utf-8" />
  <title>{escaped_title}</title>
  <style>
    body {{ font-family: Georgia, serif; line-height: 1.65; margin: 1em; }}
    pre, code {{ font-family: monospace; background: #f4f4f5; padding: 2px 4px; }}
    pre {{ padding: 10px; overflow-x: auto; }}
  </style>
</head>
<body>
{body}
</body>
</html>"#
    );

    let container_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;

    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">tildex-{escaped_title}</dc:identifier>
    <dc:title>{escaped_title}</dc:title>
    <dc:language>en</dc:language>
    <dc:creator>Tildex</dc:creator>
  </metadata>
  <manifest>
    <item id="chapter1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
  </manifest>
  <spine>
    <itemref idref="chapter1"/>
  </spine>
</package>"#
    );

    let nav = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>Navigation</title></head>
<body>
  <nav epub:type="toc"><ol><li><a href="chapter1.xhtml">{escaped_title}</a></li></ol></nav>
</body>
</html>"#
    );

    let mut zip = ZipWriter::new();
    // EPUB requires mimetype as the first uncompressed entry
    zip.add_entry("mimetype", b"application/epub+zip", false)?;
    zip.add_entry("META-INF/container.xml", container_xml.as_bytes(), true)?;
    zip.add_entry("OEBPS/content.opf", opf.as_bytes(), true)?;
    zip.add_entry("OEBPS/nav.xhtml", nav.as_bytes(), true)?;
    zip.add_entry("OEBPS/chapter1.xhtml", xhtml.as_bytes(), true)?;
    stdfs::write(&output_path, zip.finish()).map_err(|e| e.to_string())?;
    Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Publish an entire workspace of Markdown notes as linked static HTML pages.
#[command]
pub async fn export_static_site(
    folder: String,
    output_dir: String,
    style: Option<String>,
    approved: tauri::State<'_, crate::fs::commands::ApprovedPaths>,
) -> Result<usize, String> {
    let valid_folder = approved.validate(&folder, false)?;
    tokio::task::spawn_blocking(move || {
        let md_files = crate::fs::commands::collect_markdown_files(&valid_folder)?;
    let out_root = Path::new(&output_dir);
    stdfs::create_dir_all(out_root).map_err(|e| e.to_string())?;

    let mut links_html = String::from("<ul>");
    let mut count = 0usize;

    for fp in &md_files {
        let p = Path::new(fp);
        let rel = p.strip_prefix(&valid_folder).unwrap_or(p);
        let html_rel = rel.with_extension("html");
        let dest = out_root.join(&html_rel);
        if let Some(parent) = dest.parent() {
            stdfs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let source = stdfs::read_to_string(p).unwrap_or_default();
        let title = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Note").to_string();

        export_html(ExportRequest {
            doc_id: format!("site-{count}"),
            source,
            output_path: dest.to_string_lossy().into_owned(),
            title: title.clone(),
            style: style.clone(),
        })?;

        let href = html_rel.to_string_lossy().replace('\\', "/");
        links_html.push_str(&format!(
            r#"<li><a href="{}">{}</a></li>"#,
            xml_escape(&href),
            xml_escape(&title)
        ));
        count += 1;
    }
    links_html.push_str("</ul>");

    let index_html = format!(
        r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8" /><title>Tildex Site Index</title>
<style>body{{font-family:system-ui,sans-serif;max-width:740px;margin:48px auto;padding:0 24px;line-height:1.7}}li{{margin:6px 0}}a{{color:#2563eb;text-decoration:none}}a:hover{{text-decoration:underline}}</style>
</head><body><h1>Published Notes ({count})</h1>{links_html}</body></html>"#
    );
    atomic_write(&out_root.join("index.html"), &index_html).map_err(|e| e.to_string())?;
    Ok(count)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportedNote {
    pub title: String,
    pub markdown: String,
}

fn html_to_markdown(html: &str) -> String {
    let mut s = html.to_string();
    // Normalize line breaks & basic semantic tags to Markdown
    let replacements = [
        (r"(?is)<script[^>]*>.*?</script>", ""),
        (r"(?is)<style[^>]*>.*?</style>", ""),
        (r"(?is)<h1[^>]*>(.*?)</h1>", "\n# $1\n\n"),
        (r"(?is)<h2[^>]*>(.*?)</h2>", "\n## $1\n\n"),
        (r"(?is)<h3[^>]*>(.*?)</h3>", "\n### $1\n\n"),
        (r"(?is)<h[4-6][^>]*>(.*?)</h[4-6]>", "\n#### $1\n\n"),
        (r"(?is)<(?:strong|b)[^>]*>(.*?)</(?:strong|b)>", "**$1**"),
        (r"(?is)<(?:em|i)[^>]*>(.*?)</(?:em|i)>", "*$1*"),
        (r"(?is)<pre[^>]*><code[^>]*>(.*?)</code></pre>", "\n```\n$1\n```\n\n"),
        (r"(?is)<code[^>]*>(.*?)</code>", "`$1`"),
        (r#"(?is)<a[^>]*href=["']([^"']*)["'][^>]*>(.*?)</a>"#, "[$2]($1)"),
        (r"(?is)<li[^>]*>(.*?)</li>", "- $1\n"),
        (r"(?is)<blockquote[^>]*>(.*?)</blockquote>", "\n> $1\n\n"),
        (r"(?is)<hr\s*/?>", "\n---\n"),
        (r"(?is)<br\s*/?>", "\n"),
        (r"(?is)<(?:p|div)[^>]*>(.*?)</(?:p|div)>", "$1\n\n"),
    ];
    for (pat, rep) in replacements {
        if let Ok(re) = regex::Regex::new(pat) {
            s = re.replace_all(&s, rep).into_owned();
        }
    }
    if let Ok(strip_tags) = regex::Regex::new(r"<[^>]+>") {
        s = strip_tags.replace_all(&s, "").into_owned();
    }
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

fn docx_xml_to_markdown(xml: &str) -> String {
    let re_para = regex::Regex::new(r"(?s)<w:p\b[^>]*>(.*?)</w:p>").unwrap();
    let re_style = regex::Regex::new(r#"<w:pStyle\s+w:val="([^"]+)""#).unwrap();
    let re_text = regex::Regex::new(r"(?s)<w:t[^>]*>(.*?)</w:t>").unwrap();

    let mut lines: Vec<String> = Vec::new();
    for p_cap in re_para.captures_iter(xml) {
        let inner = &p_cap[1];
        let mut text = String::new();
        for t_cap in re_text.captures_iter(inner) {
            text.push_str(&t_cap[1]);
        }
        let text = text
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'");
        if text.trim().is_empty() {
            continue;
        }
        let prefix = re_style
            .captures(inner)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
            .and_then(|st| {
                if st.contains("Heading1") || st == "Title" {
                    Some("# ")
                } else if st.contains("Heading2") {
                    Some("## ")
                } else if st.contains("Heading3") {
                    Some("### ")
                } else if st.contains("List") {
                    Some("- ")
                } else {
                    None
                }
            })
            .unwrap_or("");
        lines.push(format!("{prefix}{}", text.trim()));
    }
    lines.join("\n\n")
}

/// Import a DOCX, HTML, Evernote ENEX, or plain-text document as Markdown.
#[command]
pub async fn import_document(path: String) -> Result<ImportedNote, String> {
    tokio::task::spawn_blocking(move || {
        let p = Path::new(&path);
    let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported Note").to_string();

    let markdown = match ext.as_str() {
        "docx" => {
            let bytes = stdfs::read(p).map_err(|e| e.to_string())?;
            let xml_bytes = read_zip_entry(&bytes, "word/document.xml")?;
            let xml = String::from_utf8_lossy(&xml_bytes).into_owned();
            docx_xml_to_markdown(&xml)
        }
        "html" | "htm" => {
            let raw = stdfs::read_to_string(p).map_err(|e| e.to_string())?;
            html_to_markdown(&raw)
        }
        "enex" => {
            let raw = stdfs::read_to_string(p).map_err(|e| e.to_string())?;
            let re_note = regex::Regex::new(r"(?s)<note>.*?<title>(.*?)</title>.*?<content><!\[CDATA\[(.*?)\]\]></content>.*?</note>").map_err(|e| e.to_string())?;
            let mut parts = Vec::new();
            for cap in re_note.captures_iter(&raw) {
                let n_title = cap[1].trim();
                let n_md = html_to_markdown(&cap[2]);
                parts.push(format!("# {n_title}\n\n{n_md}"));
            }
            if parts.is_empty() {
                html_to_markdown(&raw)
            } else {
                parts.join("\n\n---\n\n")
            }
        }
        _ => stdfs::read_to_string(p).map_err(|e| e.to_string())?,
    };

    Ok(ImportedNote {
        title: format!("{stem}.md"),
        markdown,
    })
    })
    .await
    .map_err(|e| e.to_string())?
}
