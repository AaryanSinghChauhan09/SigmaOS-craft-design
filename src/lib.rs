#![forbid(unsafe_code)]
//! Craft UI/UX design canvas and token engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors raised by design canvas operations.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DesignError {
    #[error("layer not found: {0}")]
    LayerNotFound(String),
    #[error("duplicate layer id: {0}")]
    DuplicateLayer(String),
    #[error("invalid dimensions: {width}x{height}")]
    InvalidDimensions { width: u32, height: u32 },
}

/// Supported vector layer primitives.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    Rect {
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        fill: String,
    },
    Circle {
        cx: i32,
        cy: i32,
        r: u32,
        fill: String,
    },
    Text {
        x: i32,
        y: i32,
        content: String,
        fill: String,
    },
}

/// A named layer on a Craft artboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DesignLayer {
    pub id: String,
    pub visible: bool,
    pub kind: LayerKind,
}

/// A named design-system color token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorToken {
    pub name: String,
    pub hex: String,
}

/// Artboard document with layers, tokens, and SVG/CSS export.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignCanvas {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub layers: Vec<DesignLayer>,
    pub tokens: Vec<ColorToken>,
}

impl DesignCanvas {
    /// Creates a new artboard, failing fast on zero dimensions.
    pub fn new(name: impl Into<String>, width: u32, height: u32) -> Result<Self, DesignError> {
        if width == 0 || height == 0 {
            return Err(DesignError::InvalidDimensions { width, height });
        }
        Ok(Self {
            name: name.into(),
            width,
            height,
            layers: Vec::new(),
            tokens: Vec::new(),
        })
    }

    /// Adds a layer, rejecting duplicate IDs.
    pub fn add_layer(&mut self, layer: DesignLayer) -> Result<(), DesignError> {
        if self.layers.iter().any(|l| l.id == layer.id) {
            return Err(DesignError::DuplicateLayer(layer.id));
        }
        self.layers.push(layer);
        Ok(())
    }

    /// Toggles visibility of a layer by ID.
    pub fn set_visible(&mut self, id: &str, visible: bool) -> Result<(), DesignError> {
        let layer = self
            .layers
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or_else(|| DesignError::LayerNotFound(id.to_string()))?;
        layer.visible = visible;
        Ok(())
    }

    /// Registers a design token.
    pub fn add_token(&mut self, name: impl Into<String>, hex: impl Into<String>) {
        self.tokens.push(ColorToken {
            name: name.into(),
            hex: hex.into(),
        });
    }

    /// Exports CSS custom properties for all registered color tokens.
    pub fn to_css_tokens(&self) -> String {
        let mut out = String::from(":root {\n");
        for t in &self.tokens {
            out.push_str(&format!("  --{}: {};\n", t.name, t.hex));
        }
        out.push_str("}\n");
        out
    }

    /// Exports visible layers as an SVG document.
    pub fn to_svg(&self) -> String {
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\">\n",
            self.width, self.height
        );
        for layer in self.layers.iter().filter(|l| l.visible) {
            match &layer.kind {
                LayerKind::Rect { x, y, w, h, fill } => {
                    svg.push_str(&format!(
                        "<rect id=\"{}\" x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"{fill}\"/>\n",
                        layer.id
                    ));
                }
                LayerKind::Circle { cx, cy, r, fill } => {
                    svg.push_str(&format!(
                        "<circle id=\"{}\" cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"{fill}\"/>\n",
                        layer.id
                    ));
                }
                LayerKind::Text {
                    x,
                    y,
                    content,
                    fill,
                } => {
                    svg.push_str(&format!(
                        "<text id=\"{}\" x=\"{x}\" y=\"{y}\" fill=\"{fill}\">{content}</text>\n",
                        layer.id
                    ));
                }
            }
        }
        svg.push_str("</svg>\n");
        svg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_canvas_layers_tokens_and_svg_export_aaa() {
        // Arrange
        let mut canvas = DesignCanvas::new("Hero", 800, 600).unwrap();
        canvas.add_token("brand-primary", "#2563eb");
        canvas
            .add_layer(DesignLayer {
                id: "bg".into(),
                visible: true,
                kind: LayerKind::Rect {
                    x: 0,
                    y: 0,
                    w: 800,
                    h: 600,
                    fill: "#2563eb".into(),
                },
            })
            .unwrap();
        canvas
            .add_layer(DesignLayer {
                id: "hidden".into(),
                visible: false,
                kind: LayerKind::Circle {
                    cx: 100,
                    cy: 100,
                    r: 40,
                    fill: "#ffffff".into(),
                },
            })
            .unwrap();

        // Act
        let svg = canvas.to_svg();
        let css = canvas.to_css_tokens();

        // Assert
        assert!(svg.contains("id=\"bg\""));
        assert!(!svg.contains("id=\"hidden\""));
        assert!(css.contains("--brand-primary: #2563eb;"));
    }

    #[test]
    fn test_zero_dimensions_and_missing_layer_fail_fast_aaa() {
        // Arrange & Act
        let bad = DesignCanvas::new("Bad", 0, 100);
        let mut ok = DesignCanvas::new("Ok", 100, 100).unwrap();
        let missing = ok.set_visible("nope", false);

        // Assert
        assert!(matches!(bad, Err(DesignError::InvalidDimensions { .. })));
        assert_eq!(missing, Err(DesignError::LayerNotFound("nope".into())));
    }
}
