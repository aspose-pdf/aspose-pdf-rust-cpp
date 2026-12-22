use serde::Deserialize;

/// PdfFont contains information about a font in PDF-document.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PdfFont {
    /// BaseFont value of PDF font object (PostScript name)
    pub base_font: String,

    /// decoded font name in a readable form
    pub decoded_font_name: String,

    /// font name of the Font object
    pub font_name: String,

    /// indicates whether the font is installed in the system
    pub is_accessible: bool,

    /// indicates whether the font is embedded
    pub is_embedded: bool,

    /// indicates whether the font is a subset
    pub is_subset: bool,
}
