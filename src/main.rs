use std::time::Instant;
use vexide::{display::Rect, math::Point2, prelude::*};

pub mod minecraft;

use crate::minecraft::Minecraft;

#[vexide::main]
async fn main(p: Peripherals) {
    const FRAMEBUFFER_WIDTH: usize = Display::HORIZONTAL_RESOLUTION as _;
    const FRAMEBUFFER_HEIGHT: usize = Display::VERTICAL_RESOLUTION as _;

    let mut display = p.display;

    let mut map = unsafe { Box::new_zeroed().assume_init() };
    let mut texmap = unsafe { Box::new_zeroed().assume_init() };
    let mut framebuffer = unsafe {
        Box::<[u32; const { FRAMEBUFFER_WIDTH * FRAMEBUFFER_HEIGHT }]>::new_zeroed().assume_init()
    };

    let mc = Minecraft::new(0x12345678910, &mut map, &mut texmap);

    let start = Instant::now();

    loop {
        let tick = start.elapsed().as_millis() as u64;

        mc.render(
            bytemuck::cast_slice_mut(framebuffer.as_mut_slice()),
            FRAMEBUFFER_WIDTH,
            FRAMEBUFFER_HEIGHT,
            tick,
        );

        display.draw_buffer(
            Rect::from_dimensions(
                Point2 { x: 0, y: 0 },
                FRAMEBUFFER_WIDTH as _,
                FRAMEBUFFER_HEIGHT as _,
            ),
            bytemuck::cast_slice_mut(framebuffer.as_mut_slice()),
        );
    }
}
