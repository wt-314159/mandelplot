use num::complex::Complex;
use std::str::FromStr;
use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use std::fs::File;
use rayon::prelude::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // bounds, upper left, lower right
    if args.len() != 5 {
        eprintln!("Usage: {} FILE PIXELS UPPERLEFT LOWERRIGHT", args[0]);
        eprint!("Example: {} mandel.png 1000x750 -1.20,0.35 -1,0.20", args[0]);
        std::process::exit(1);
    }

    let bounds = parse_pairs(&args[2], 'x')
        .expect("Error parsing image dimensions");
    let upper_left = parse_complex(&args[3])
        .expect("Error parsing upper left value");
    let lower_right = parse_complex(&args[4])
        .expect("Error parsing lower right value");

    let mut pixels = vec![0; bounds.0 * bounds.1];

    let rows: Vec<&mut [u8]> = pixels.chunks_mut(bounds.0).collect();
    rows.into_par_iter()
        .enumerate()
        .for_each(|(i, row)| {
        let top = i;
        let row_bounds = (bounds.0, 1);
        let row_upper_left = pixel_to_point(bounds, (0, top), upper_left, lower_right);
        let row_lower_right = pixel_to_point(bounds, (bounds.0, top + 1), upper_left, lower_right);

        render(row, row_bounds, row_upper_left, row_lower_right);
    });

    write_image(&args[1], &mut pixels, bounds)
        .expect("Error writing PNG file");
}

fn write_image(
    filename: &str,
    pixels: &[u8],
    bounds: (usize, usize),
) -> Result<(), std::io::Error> {
    let output = File::create(filename)?;
    let encoder = PngEncoder::new(output);
    encoder.write_image(
        &pixels, 
        bounds.0 as u32, 
        bounds.1 as u32, 
        ExtendedColorType::L8)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
    Ok(())
}

fn parse_complex(s: &str) -> Option<Complex<f64>> {
    match parse_pairs::<f64>(s, ',') {
        Some((re, im)) => Some(Complex { re, im }),
        None => None,
    }
}

fn parse_pairs<T: FromStr>(s: &str, separator: char) -> Option<(T, T)> {
    match s.find(separator) {
        None => None,
        Some(index) =>
            match(s[..index].parse::<T>(), s[index + 1..].parse::<T>()) {
                (Ok(l), Ok(r)) => Some((l, r)),
                _ => None,
            }
    }
}

fn escape_velocity(c: Complex<f64>, limit: usize) -> Option<usize> {
    let mut z = Complex { re: 0.0, im: 0.0 };
    for i in 0..limit {
        if z.norm_sqr() > 4.0 {
            return Some(i);
        }
        z = z * z + c;
    }
    None
}

fn render(
    pixels: &mut [u8],
    bounds: (usize, usize),
    upper_left: Complex<f64>,
    lower_right: Complex<f64>,
) {
    for row in 0..bounds.1 {
        for column in 0..bounds.0 {
            let point = pixel_to_point(
                bounds,
                (column, row),
                upper_left,
                lower_right,
            );
            pixels[row * bounds.0 + column] =
                match escape_velocity(point, 255) {
                    None => 0,
                    Some(count) => 255 - count as u8,
                };
        }
    }
}

fn pixel_to_point(
    bounds: (usize, usize),
    pixel: (usize, usize),
    upper_left: Complex<f64>,
    lower_right: Complex<f64>,
) -> Complex<f64> {
    let (width, height) = (
        lower_right.re - upper_left.re,
        lower_right.im - upper_left.im,
    );
    Complex {
        re: upper_left.re + pixel.0 as f64 * width / bounds.0 as f64,
        im: upper_left.im + pixel.1 as f64 * height / bounds.1 as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_complex() {
        assert_eq!(
            parse_complex("1,2"),
            Some(Complex { re: 1.0, im: 2.0 })
        );
        assert_eq!(
            parse_complex("-1.2,0.35"),
            Some(Complex { re: -1.2, im: 0.35 })
        );
        assert_eq!(
            parse_complex(",-2"),
            None
        );
    }
}