// Only the emulator job compiles this fixture. Use the normal import and player paths.
use crate::state::{State, local};
#[cfg(windows)]
use crate::windows::Player;
use rune::FileHandle;
#[cfg(not(windows))]
use rune::Player;
use voidwave_core::job::worker;

pub(super) fn init() -> State {
    let file = FileHandle::from_bytes("probe.wav", include_bytes!("../target/probe.wav").to_vec());
    let mut state = State {
        title: "Playback test".into(),
        ..State::default()
    };
    state.playback.begin_load();
    state.loading = Some(worker(move || local(file)));
    state
}

pub(super) fn observe(player: &Player) {
    static REPORTED: std::sync::Once = std::sync::Once::new();
    if player.is_playing() && player.time() >= 0.5 {
        REPORTED.call_once(|| println!("Voidwave audio position advanced"));
    }
}
