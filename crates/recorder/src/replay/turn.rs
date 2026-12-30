use super::part::Part;
use crate::feed::Feed;
use crate::job::open_writer;
use crate::recorder::Order;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};
use windows::core::Error;
use yncorkit_video::Result;
use yncorkit_video::device::Device;
use yncorkit_video::media::MediaSession;
use yncorkit_video::types::Shape;
use yncorkit_video::writer::Writer;

pub struct Turn {
    path: PathBuf,
    thread: JoinHandle<Result<Writer>>,
}

pub fn close(feed: Feed, part: Arc<Part>) -> Result<JoinHandle<()>> {
    Ok(Builder::new().name("replay-close".to_owned()).spawn(move || {
        let _ = part.closed.set(feed.finish());
    })?)
}

impl Turn {
    pub fn prepare(path: PathBuf, order: &Order, shape: Shape, device: &Device) -> Result<Self> {
        let (order, device) = (order.clone(), device.clone());
        let target = path.clone();
        let thread = Builder::new().name("replay-next".to_owned()).spawn(move || {
            let _session = MediaSession::open()?;
            let (writer, _) = open_writer(&target, &order, shape, false, false, &device)?;
            Ok(writer)
        })?;
        Ok(Self { path, thread })
    }

    pub fn is_ready(&self) -> bool {
        self.thread.is_finished()
    }

    pub fn take(self) -> Result<(PathBuf, Writer)> {
        let writer = self.thread.join().map_err(|_| Error::empty())??;
        Ok((self.path, writer))
    }
}
