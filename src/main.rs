use image::image_dimensions;
use num_rational::Ratio;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let p = PathBuf::from("test.jpg");

    let (h, w) = image_dimensions(p)?;

    let aspect_ratio = Ratio::new(w, h);

    println!("H: {h}\nW:{w}");
    println!("Aspect ratio: {}", aspect_ratio);

    Ok(())
}
