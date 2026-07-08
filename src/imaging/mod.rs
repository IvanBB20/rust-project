pub mod edge_detect;
pub mod filters;
pub mod flood_fill;
pub mod histogram;

use image::{DynamicImage, Rgb, RgbImage};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlipAxis {
    Horizontal,
    Vertical,
}

/// The set of image operations exposed to the frontend, together with
/// whatever parameters each one needs. Deserialized straight from the
/// request's JSON `params` field.
#[derive(Debug, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case")]
pub enum Operation {
    EdgeDetect,
    HistogramEqualization,
    FloodFill {
        x: u32,
        y: u32,
        color: [u8; 3],
        tolerance: f64,
    },
    Grayscale,
    Invert,
    Brightness {
        delta: i32,
    },
    Contrast {
        amount: f32,
    },
    Saturation {
        amount: f32,
    },
    HueRotate {
        degrees: f32,
    },
    Blur {
        sigma: f32,
    },
    Sharpen {
        amount: f32,
    },
    Sepia,
    Emboss,
    Pixelate {
        block_size: u32,
    },
    Vignette {
        strength: f64,
    },
    Threshold {
        level: u8,
    },
    Posterize {
        levels: u8,
    },
    Rotate {
        degrees: u16,
    },
    Flip {
        axis: FlipAxis,
    },
}

impl Operation {
    pub fn name(&self) -> &'static str {
        match self {
            Operation::EdgeDetect => "edge_detect",
            Operation::HistogramEqualization => "histogram_equalization",
            Operation::FloodFill { .. } => "flood_fill",
            Operation::Grayscale => "grayscale",
            Operation::Invert => "invert",
            Operation::Brightness { .. } => "brightness",
            Operation::Contrast { .. } => "contrast",
            Operation::Saturation { .. } => "saturation",
            Operation::HueRotate { .. } => "hue_rotate",
            Operation::Blur { .. } => "blur",
            Operation::Sharpen { .. } => "sharpen",
            Operation::Sepia => "sepia",
            Operation::Emboss => "emboss",
            Operation::Pixelate { .. } => "pixelate",
            Operation::Vignette { .. } => "vignette",
            Operation::Threshold { .. } => "threshold",
            Operation::Posterize { .. } => "posterize",
            Operation::Rotate { .. } => "rotate",
            Operation::Flip { .. } => "flip",
        }
    }

    pub fn apply(&self, img: &DynamicImage) -> RgbImage {
        match *self {
            Operation::EdgeDetect => edge_detect::edge_detect(img),
            Operation::HistogramEqualization => histogram::histogram_equalization(img),
            Operation::FloodFill {
                x,
                y,
                color,
                tolerance,
            } => flood_fill::flood_fill(&img.to_rgb8(), (x, y), Rgb(color), tolerance),
            Operation::Grayscale => filters::grayscale(img),
            Operation::Invert => filters::invert(img),
            Operation::Brightness { delta } => filters::brightness(img, delta),
            Operation::Contrast { amount } => filters::contrast(img, amount),
            Operation::Saturation { amount } => filters::saturation(img, amount),
            Operation::HueRotate { degrees } => filters::hue_rotate(img, degrees),
            Operation::Blur { sigma } => filters::blur(img, sigma),
            Operation::Sharpen { amount } => filters::sharpen(img, amount),
            Operation::Sepia => filters::sepia(img),
            Operation::Emboss => filters::emboss(img),
            Operation::Pixelate { block_size } => filters::pixelate(img, block_size),
            Operation::Vignette { strength } => filters::vignette(img, strength),
            Operation::Threshold { level } => filters::threshold(img, level),
            Operation::Posterize { levels } => filters::posterize(img, levels),
            Operation::Rotate { degrees } => filters::rotate(img, degrees),
            Operation::Flip { axis } => filters::flip(img, axis),
        }
    }
}
