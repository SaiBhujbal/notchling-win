//! bob-hands.exe: one JSON object per line on stdin ({id, op, ...}), one reply per line on stdout
//! ({id, ok, ...} or {id, error}), plus events: {"event":"fn","down":bool} or {"event":"fn","cancel":true}
//! for hold Ctrl+Win dictation, {"event":"stop"} for Esc twice, and {"event":"taskbar",...} whenever the
//! taskbar's shape changes. Same protocol as native/hands.swift on the Mac.

fn main() {
    if std::env::args().any(|a| a == "--selftest") {
        match bob_hands::selftest() {
            Ok(()) => println!("ok"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    #[cfg(windows)]
    std::process::exit(bob_hands::win::run());
    #[cfg(not(windows))]
    {
        eprintln!("bob-hands runs on Windows only; build it with --target x86_64-pc-windows-msvc (or -gnu).");
        std::process::exit(2);
    }
}
