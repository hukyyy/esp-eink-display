use embedded_graphics::{
    image::{Image, ImageRaw},
    prelude::*,
};
use log::info;

#[cfg(feature = "graphics")]
use epd_waveshare::color::Color;

use crate::widgets::Widget;

pub struct FerrisWidget<'a> {
    raw_image: ImageRaw<'a, Color>,
}

impl<'a> FerrisWidget<'a> {
    pub fn new() -> Self {
        let data = include_bytes!("../../assets/img/ferris.raw");
        let raw_image = ImageRaw::<Color>::new(data, 460);

        FerrisWidget { raw_image }
    }
}

impl<'a> Widget for FerrisWidget<'a> {
    fn refresh_data(&mut self, wifi_connection: &mut crate::wifi::WifiConnection) {}
    fn draw(&self, display: &mut Box<epd_waveshare::epd7in5_v2::Display7in5>) {
        info!("About to draw ferris!");
        let image = Image::new(&self.raw_image, Point::zero());
        image.draw(*display.as_mut()).unwrap();
    }
}
