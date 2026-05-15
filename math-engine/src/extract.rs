use crate::ast::{AstContext, ImageMeta, InputFormat, MathKind, MathNode, Node};
use uuid::Uuid;

/// Extract math content from image bytes.
/// Phase 1: detect metadata (dimensions, format).
/// Phase 2: if NVIDIA_NIM_API_KEY is set, call vision LLM to extract LaTeX.
pub async fn extract_from_image(bytes: &[u8], filename: Option<&str>) -> AstContext {
    let (width, height, fmt) = detect_image_info(bytes);
    let meta = ImageMeta {
        width,
        height,
        format: fmt.clone(),
        size_bytes: bytes.len() as u64,
    };

    let mime = crate::vision::format_to_mime(&fmt);
    let label = filename.unwrap_or("image.unknown");

    // Attempt vision LLM extraction
    let (extracted_text, latex, used_vision) = match std::env::var("NVIDIA_NIM_API_KEY") {
        Ok(api_key) => {
            match crate::vision::extract_latex_from_image(bytes, mime, &api_key).await {
                Ok(latex) => {
                    let clean = clean_latex(&latex);
                    (clean.clone(), Some(latex), true)
                }
                Err(e) => {
                    let fallback = format!(
                        "[Image: {} {}×{} {} — vision extraction failed: {e}]",
                        label, width, height, fmt
                    );
                    (fallback, None, false)
                }
            }
        }
        Err(_) => {
            let fallback = format!(
                "[Image: {} {}×{} {} — set NVIDIA_NIM_API_KEY for vision extraction]",
                label, width, height, fmt
            );
            (fallback, None, false)
        }
    };

    let raw = extracted_text.clone();

    AstContext {
        id: Uuid::new_v4().to_string(),
        input_format: if used_vision {
            InputFormat::Latex
        } else {
            InputFormat::ImageOcr
        },
        root: Node::Math(MathNode {
            kind: MathKind::Expression,
            value: Some(extracted_text),
            latex,
            children: vec![],
            proof: None,
        }),
        raw,
        errors: if used_vision { vec![] } else { vec![] },
        image_meta: Some(meta),
    }
}

fn clean_latex(latex: &str) -> String {
    let s = latex.trim();
    // Strip markdown code fences
    let s = s.strip_prefix("```latex").unwrap_or(s);
    let s = s.strip_prefix("```").unwrap_or(s);
    let s = s.strip_suffix("```").unwrap_or(s);
    s.trim().to_string()
}

/// Detect image dimensions and format from magic bytes.
fn detect_image_info(bytes: &[u8]) -> (u32, u32, String) {
    // PNG: 8-byte signature + IHDR at offset 16 (width at 16, height at 20)
    if bytes.len() > 24 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return (w, h, "png".into());
    }

    // JPEG: SOI marker 0xFF 0xD8
    if bytes.len() > 2 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut i = 2;
        while i + 4 < bytes.len() {
            if bytes[i] != 0xFF {
                break;
            }
            let marker = bytes[i + 1];
            if marker == 0xC0 || marker == 0xC2 {
                if i + 7 < bytes.len() {
                    let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                    let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
                    return (w, h, "jpeg".into());
                }
                break;
            }
            if i + 2 >= bytes.len() {
                break;
            }
            let seg_len =
                u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
            i += 2 + seg_len;
        }
        return (0, 0, "jpeg".into());
    }

    // GIF: GIF89a or GIF87a, width at offset 6 (LE), height at 8
    if bytes.len() > 10 && (&bytes[0..6] == b"GIF89a" || &bytes[0..6] == b"GIF87a")
    {
        let w = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
        let h = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;
        return (w, h, "gif".into());
    }

    // WebP: RIFF + WEBP
    if bytes.len() > 20 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
    {
        return (0, 0, "webp".into());
    }

    (0, 0, "unknown".into())
}
