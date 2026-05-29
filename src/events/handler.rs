use crossterm::event::{Event, EventStream};
use futures_util::StreamExt;
use tokio::sync::mpsc;
use tracing::error;

use super::AppEvent;

/// Spawn a task that reads crossterm events and forwards them to the app event channel
pub fn spawn_event_reader(tx: mpsc::Sender<AppEvent>) {
    tokio::spawn(async move {
        let mut reader = EventStream::new();
        loop {
            match reader.next().await {
                Some(Ok(event)) => {
                    let app_event = match event {
                        Event::Key(key) => AppEvent::Key(key),
                        Event::Mouse(mouse) => AppEvent::Mouse(mouse),
                        Event::Resize(w, h) => AppEvent::Resize(w, h),
                        _ => continue,
                    };
                    if tx.send(app_event).await.is_err() {
                        break;
                    }
                }
                Some(Err(e)) => {
                    error!("Terminal event error: {}", e);
                }
                None => break,
            }
        }
    });
}
