pub mod edge_detect;
pub mod filters;
pub mod flood_fill;
pub mod histogram;

use image::{DynamicImage, Rgb, RgbImage};
use serde::Deserialize;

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
    Blur {
        sigma: f32,
    },
    Sepia,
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
            Operation::Blur { .. } => "blur",
            Operation::Sepia => "sepia",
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
            Operation::Blur { sigma } => filters::blur(img, sigma),
            Operation::Sepia => filters::sepia(img),
        }
    }
}
