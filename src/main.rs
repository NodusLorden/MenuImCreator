#![windows_subsystem = "windows"]

use std::env;
use std::path::Path;
use win_msgbox::Okay;
use std::result::Result;
use std::error::Error;
use std::process::exit;


fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        exit(0);

    } else if args.len() == 2 {

        let folder_path = &args[1];

        if !Path::new(folder_path).exists() {
            show_error("Error", &format!("Folder '{}' does not exist", folder_path));
            exit(1);
        }

        if !Path::new(folder_path).is_dir() {
            show_error("Error", &format!("'{}' is not a folder", folder_path));
            exit(1);
        }

        match get_clipboard_image() {
            Ok((image_data, width, height)) => {
                if let Err(e) = save_image_as_png(folder_path, &image_data, width, height) {
                    show_error("Save Error", &format!("Failed to save image: {}", e));
                    exit(1);
                }
            }
            Err(e) => {
                show_error("Clipboard Error", &format!("{}", e));
                exit(1);
            }
        }
    } else {
        show_error("Error", "Usage: program <folder_path> or just program to register");
        exit(1);
    }

    Ok(())
}


fn get_clipboard_image() -> Result<(Vec<u8>, u32, u32), Box<dyn Error>> {
    let mut clipboard = arboard::Clipboard::new()?;

    if let Ok(image_data) = clipboard.get_image() {
        Ok((image_data.bytes.into(), image_data.width as u32, image_data.height as u32))
    } else {
        Err("No image found in clipboard or clipboard is not accessible".into())
    }
}

fn save_image_as_png(
    folder_path: &str,
    image_data: &[u8],
    width: u32,
    height: u32,
) -> Result<(), Box<dyn Error>> {
    use chrono::Local;

    let timestamp = Local::now().format("%Y-%m-%d_%H%M%S");
    let file_name = format!("Image_{}.png", timestamp);
    let file_path = Path::new(folder_path).join(&file_name);

    let image = image::RgbaImage::from_raw(width, height, image_data.to_vec())
        .ok_or("Failed to create image from clipboard data")?;

    image.save_with_format(&file_path, image::ImageFormat::Png)?;

    Ok(())
}

fn show_error(title: &str, message: &str) {
    let _ = win_msgbox::error::<Okay>(message).title(title).show();
}
