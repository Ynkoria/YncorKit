use gpui::*;
use std::sync::Arc;
use std::time::Duration;
use yncorkit_platform::media::{Player, Press, picture, press, read_players};

const PAUSE: Duration = Duration::from_secs(1);

type Song = [String; 3];

pub struct Playing {
    pub players: Option<Vec<Player>>,
    pub has_failed: bool,
    picture: Option<(Song, Option<Arc<Image>>)>,
    _reading: Task<()>,
    _picture: Option<Task<()>>,
    _press: Option<Task<()>>,
    _forgetting: Subscription,
}

impl Playing {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            players: None,
            has_failed: false,
            picture: None,
            _reading: read(cx),
            _picture: None,
            _press: None,
            _forgetting: cx.on_release(|this, cx| this.forget_picture(cx)),
        }
    }

    pub fn first(&self) -> Option<&Player> {
        let players = self.players.as_ref()?;
        players.iter().find(|player| player.is_playing).or(players.first())
    }

    pub fn picture(&self) -> Option<Arc<Image>> {
        self.picture.as_ref().and_then(|(_, image)| image.clone())
    }

    fn forget_picture(&mut self, cx: &mut App) {
        if let Some((_, Some(old))) = self.picture.take() {
            old.remove_asset(cx);
        }
    }

    fn take(&mut self, players: Vec<Player>, cx: &mut Context<Self>) {
        if self.players.as_ref() != Some(&players) {
            self.players = Some(players);
            cx.notify();
        }
        self.read_picture(cx);
    }

    fn read_picture(&mut self, cx: &mut Context<Self>) {
        let Some(song) = self.first().map(song_of) else {
            return self.forget_picture(cx);
        };
        if self.picture.as_ref().is_some_and(|(known, _)| *known == song) {
            return;
        }
        self.forget_picture(cx);
        self.picture = Some((song.clone(), None));
        let id = song[0].clone();
        let job = cx.background_spawn(async move { picture(&id).ok().and_then(decoded) });
        self._picture = Some(cx.spawn(async move |this, cx| {
            let image = job.await;
            let _ = this.update(cx, |this, cx| {
                if this.first().is_some_and(|player| song_of(player) == song) {
                    this.picture = Some((song, image));
                    cx.notify();
                }
            });
        }));
    }

    pub fn press(&mut self, id: String, wanted: Press, cx: &mut Context<Self>) {
        let job = cx.background_spawn(async move { press(&id, wanted) });
        self._press = Some(cx.spawn(async move |this, cx| {
            let has_worked = job.await.unwrap_or(false);
            let _ = this.update(cx, |this, cx| {
                this.has_failed = !has_worked;
                this._reading = read(cx);
                cx.notify();
            });
        }));
    }
}

fn song_of(player: &Player) -> Song {
    [&player.id, &player.title, &player.artist].map(String::clone)
}

fn read(cx: &mut Context<Playing>) -> Task<()> {
    cx.spawn(async move |this, cx| {
        loop {
            let players = cx.background_spawn(async { read_players() }).await;
            if this.update(cx, |this, cx| this.take(players.unwrap_or_default(), cx)).is_err() {
                return;
            }
            cx.background_executor().timer(PAUSE).await;
        }
    })
}

fn decoded(bytes: Vec<u8>) -> Option<Arc<Image>> {
    let format = match bytes.as_slice() {
        [0x89, b'P', b'N', b'G', ..] => ImageFormat::Png,
        [0xff, 0xd8, 0xff, ..] => ImageFormat::Jpeg,
        [b'B', b'M', ..] => ImageFormat::Bmp,
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => ImageFormat::Webp,
        _ => return None,
    };
    Some(Arc::new(Image::from_bytes(format, bytes)))
}

#[cfg(test)]
mod tests {
    use super::decoded;

    #[test]
    fn only_known_pictures_are_shown() {
        assert!(decoded(vec![0xff, 0xd8, 0xff, 0xe0]).is_some());
        assert!(decoded(b"<svg>".to_vec()).is_none() && decoded(Vec::new()).is_none());
    }
}
