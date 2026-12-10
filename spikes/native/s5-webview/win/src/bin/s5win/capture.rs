use std::cell::RefCell;
use std::rc::Rc;

use webview2_com::CapturePreviewCompletedHandler;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG, COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG,
};
use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;

use crate::web::Slot;

pub type Shot = Rc<RefCell<Option<Result<Vec<u8>, String>>>>;

unsafe fn read_all(stream: &IStream) -> Result<Vec<u8>, String> {
    unsafe {
        stream.Seek(0, STREAM_SEEK_SET, None).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let mut chunk = vec![0u8; 1 << 20];
        loop {
            let mut read = 0u32;
            let hr = stream.Read(chunk.as_mut_ptr().cast(), chunk.len() as u32, Some(&mut read));
            if hr.is_err() || read == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..read as usize]);
        }
        Ok(out)
    }
}

pub fn start(slot: &Slot, jpeg: bool) -> Shot {
    let cell: Shot = Rc::new(RefCell::new(None));
    let c2 = cell.clone();
    let result = unsafe {
        (|| -> Result<(), String> {
            let core = slot.controller().CoreWebView2().map_err(|e| e.to_string())?;
            let stream: IStream = SHCreateMemStream(None).ok_or("stream")?;
            let target = stream.clone();
            let c3 = c2.clone();
            let handler = CapturePreviewCompletedHandler::create(Box::new(move |res| {
                let out = match res {
                    Ok(()) => read_all(&target),
                    Err(e) => Err(e.to_string()),
                };
                *c3.borrow_mut() = Some(out);
                Ok(())
            }));
            let fmt = if jpeg {
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_JPEG
            } else {
                COREWEBVIEW2_CAPTURE_PREVIEW_IMAGE_FORMAT_PNG
            };
            core.CapturePreview(fmt, &stream, &handler).map_err(|e| e.to_string())
        })()
    };
    if let Err(e) = result {
        *cell.borrow_mut() = Some(Err(e));
    }
    cell
}
