use opencv::{highgui, prelude::*, videoio};
fn main() -> opencv::Result<()> {
    let mut cam = videoio::VideoCapture::new(0, videoio::CAP_ANY)?;

    if !cam.is_opened()? {
        panic!("CAM NOT OPENNED");
    }

    loop {
        let mut frame = Mat::default();
        cam.read(&mut frame)?;

        if frame.empty() {
            continue;
        }

        highgui::imshow("", &frame)?;

        if highgui::wait_key(1)? == 'q' as i32 {
            break;
        }
    }

    Ok(())
}
