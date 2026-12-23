//! Composition root: deklarasi modul dan titik masuk. Tanpa logika UI/state.

#[cfg(voidwave_emulator)]
mod emulator;
mod state;
mod ui;
#[cfg(windows)]
mod windows;

use rune::AppSpec;

/// Ukuran awal jendela desktop. Ponsel mengikuti permukaan layar.
#[cfg(windows)]
const WINDOW: (f32, f32) = (1100.0, 760.0);
#[cfg(not(windows))]
const WINDOW: (f32, f32) = (460.0, 760.0);

pub fn start() {
    #[cfg(voidwave_emulator)]
    let init = emulator::init;
    #[cfg(not(voidwave_emulator))]
    let init = state::State::default;
    rune::run(AppSpec {
        poll: Some(state::poll),
        ..AppSpec::new("Voidwave", WINDOW, init, ui::view)
    });
}

rune::android_main!(start);
