use std::time::{Duration, Instant};

use enigo::{Button, Direction, Enigo, Mouse, Settings};
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyEventReceiver, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey},
};

pub struct CliqApp(pub Option<State>);

impl CliqApp {
    pub fn new() -> Self {
        Self(Some(State::new()))
    }
}

pub struct State {
    pub hotkey: HotKey,
    pub manager: GlobalHotKeyManager,
    pub enigo: Option<Enigo>,
    pub receiver: GlobalHotKeyEventReceiver,
    pub delay_ms: u64,
    pub is_enabled: bool,
    pub last_click: Instant,
    pub is_setting_hotkey: bool,
    pub is_sticky: bool,
    pub is_right_click: bool,
}

impl State {
    pub fn new() -> Self {
        let hotkey = HotKey::new(None, Code::F6);
        let manager = GlobalHotKeyManager::new().expect("failed to initialize hotkey manager");
        let _ = manager.register(hotkey);

        Self {
            hotkey,
            manager,
            enigo: Enigo::new(&Settings::default()).ok(),
            receiver: GlobalHotKeyEvent::receiver().clone(),
            delay_ms: 100,
            is_enabled: false,
            last_click: Instant::now(),
            is_setting_hotkey: false,
            is_sticky: true,
            is_right_click: false,
        }
    }

    pub fn polled_hotkey(self) -> Self {
        let pressed = std::iter::from_fn(|| self.receiver.try_recv().ok())
            .filter(|event| event.state == HotKeyState::Pressed)
            .count();

        if pressed == 0 {
            return self;
        }

        if self.is_setting_hotkey {
            return Self {
                is_setting_hotkey: false,
                ..self
            };
        }

        Self {
            is_enabled: self.is_enabled ^ (pressed % 2 == 1),
            ..self
        }
    }

    pub fn rebind_hotkey(self, next: HotKey) -> Self {
        if next == self.hotkey {
            return Self {
                is_setting_hotkey: false,
                ..self
            };
        }

        if self.manager.register(next).is_err() {
            return self;
        }

        let _ = self.manager.unregister(self.hotkey);

        Self {
            hotkey: next,
            is_setting_hotkey: false,
            ..self
        }
    }

    pub fn ticked_click(self) -> Self {
        if !self.is_enabled {
            return self;
        }

        let now = Instant::now();
        if now.duration_since(self.last_click) < Duration::from_millis(self.delay_ms) {
            return self;
        }

        let quiet = Settings {
            open_prompt_to_get_permissions: false,
            ..Settings::default()
        };
        let Some(mut enigo) = self.enigo.or_else(|| Enigo::new(&quiet).ok()) else {
            return Self {
                enigo: None,
                last_click: now,
                ..self
            };
        };

        let button = if self.is_right_click {
            Button::Right
        } else {
            Button::Left
        };
        let _ = enigo.button(button, Direction::Click);

        Self {
            enigo: Some(enigo),
            last_click: now,
            ..self
        }
    }
}
