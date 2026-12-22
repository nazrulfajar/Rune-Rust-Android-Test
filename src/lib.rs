//! Composition root: deklarasi modul dan titik masuk. Tanpa logika UI/state.

#[cfg(voidwave_emulator)]
mod emulator;
mod job;
mod music;
mod queue;
mod state;
mod ui;
#[cfg(windows)]
mod windows;

use rune::AppSpec;

pub fn start() {
    #[cfg(voidwave_emulator)]
    let init = emulator::init;
    #[cfg(not(voidwave_emulator))]
    let init = state::State::default;
    rune::run(AppSpec {
        poll: Some(state::poll),
        ..AppSpec::new("Voidwave", (460.0, 760.0), init, ui::view)
    });
}

rune::android_main!(start);
