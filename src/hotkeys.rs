//! System-wide shortcuts, so the overlay works while the meeting app has focus.
//! Default combos are Shift+Alt+<key>, registered with the
//! OS (RegisterHotKey on Windows) - not a keyboard hook.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    ToggleCollapse,
    Ask,
    Erase,
    Screenshot,
    HistoryPrev,
    HistoryNext,
    ScrollUp,
    ScrollDown,
    MoveUp,
    MoveLeft,
    MoveDown,
    MoveRight,
    OpacityDown,
    OpacityUp,
    OpacityHidden,
    OpacityVisible,
}

/// (action, key, shown key, what it does)
pub const SPEC: &[(Action, Code, &str, &str)] = &[
    (Action::ToggleCollapse, Code::KeyH, "H", "Collapse / expand window"),
    (Action::Ask, Code::KeyA, "A", "Ask AI"),
    (Action::Erase, Code::KeyD, "D", "Erase input box"),
    (Action::Screenshot, Code::KeyS, "S", "Capture & analyze screen"),
    (Action::HistoryPrev, Code::BracketLeft, "[", "Previous answer"),
    (Action::HistoryNext, Code::BracketRight, "]", "Next answer"),
    (Action::ScrollUp, Code::KeyW, "W", "Scroll answer up"),
    (Action::ScrollDown, Code::KeyX, "X", "Scroll answer down"),
    (Action::MoveUp, Code::KeyI, "I", "Move overlay up"),
    (Action::MoveLeft, Code::KeyJ, "J", "Move overlay left"),
    (Action::MoveDown, Code::KeyK, "K", "Move overlay down"),
    (Action::MoveRight, Code::KeyL, "L", "Move overlay right"),
    (Action::OpacityDown, Code::Minus, "-", "More transparent"),
    (Action::OpacityUp, Code::Equal, "=", "More opaque"),
    (Action::OpacityHidden, Code::Digit0, "0", "Hide instantly (invisible)"),
    (Action::OpacityVisible, Code::Digit9, "9", "Restore to readable"),
];

pub const PREFIX: &str = "Shift + Alt";

pub struct Hotkeys {
    _manager: GlobalHotKeyManager,
    ids: HashMap<u32, Action>,
    pub failed: Vec<&'static str>,
}

pub enum Press {
    Down(Action),
    Up(Action),
}

impl Hotkeys {
    /// Must run on the UI thread (the OS delivers hotkeys to its message queue).
    pub fn start() -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;
        let mut ids = HashMap::new();
        let mut failed = Vec::new();
        for (action, code, key, _) in SPEC {
            let hk = HotKey::new(Some(Modifiers::SHIFT | Modifiers::ALT), *code);
            match manager.register(hk) {
                Ok(()) => {
                    ids.insert(hk.id(), *action);
                }
                Err(_) => failed.push(*key),
            }
        }
        Some(Self { _manager: manager, ids, failed })
    }

    pub fn poll(&self) -> Vec<Press> {
        let mut out = Vec::new();
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if let Some(a) = self.ids.get(&ev.id) {
                out.push(match ev.state {
                    HotKeyState::Pressed => Press::Down(*a),
                    HotKeyState::Released => Press::Up(*a),
                });
            }
        }
        out
    }
}
