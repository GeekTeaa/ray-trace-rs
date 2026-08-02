mod vec3;

use crate::vec3::Color;
use std::io::{self, Write};

fn main() {
    // Image
    let image_width: u32 = 256;
    let image_height: u32 = 256;

    // Render
    println!("P3\n{} {}\n255\n", image_width, image_height);

    for i in 0..image_height {
        for j in 0..image_width {
            eprint!("\rScanlines remaining: {} ", image_height - j);
            io::stderr().flush().unwrap();

            let color = Color::new(
                (i as f64) / ((image_width - 1) as f64),
                (j as f64) / ((image_height - 1) as f64),
                0_f64,
            );
            println!("{}", color);
        }
    }

    eprintln!("\rDone~                          ");
}
