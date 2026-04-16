/// Input control module — translates mobile commands into mouse/keyboard actions.
use enigo::{
    Axis, Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum InputCommand {
    /// Move the mouse to absolute screen coordinates.
    #[serde(rename = "mouse_move")]
    MouseMove { x: i32, y: i32 },

    /// Click a mouse button.
    #[serde(rename = "mouse_click")]
    MouseClick {
        button: MouseButton,
        #[serde(default)]
        double: bool,
    },

    /// Press and hold (for drag start).
    #[serde(rename = "mouse_down")]
    MouseDown { button: MouseButton },

    /// Release (for drag end).
    #[serde(rename = "mouse_up")]
    MouseUp { button: MouseButton },

    /// Scroll.
    #[serde(rename = "scroll")]
    Scroll { dx: i32, dy: i32 },

    /// Type a string of text.
    #[serde(rename = "key_text")]
    KeyText { text: String },

    /// Press a special key.
    #[serde(rename = "key_special")]
    KeySpecial { key: SpecialKey },

    /// Key combo (e.g., Ctrl+C).
    #[serde(rename = "key_combo")]
    KeyCombo { modifiers: Vec<Modifier>, key: String },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpecialKey {
    Enter,
    Tab,
    Escape,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Meta,
}

pub struct InputHandler {
    enigo: Enigo,
}

impl InputHandler {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let enigo = Enigo::new(&Settings::default())?;
        Ok(Self { enigo })
    }

    pub fn execute(&mut self, cmd: InputCommand) -> Result<(), Box<dyn std::error::Error>> {
        match cmd {
            InputCommand::MouseMove { x, y } => {
                self.enigo.move_mouse(x, y, Coordinate::Abs)?;
            }
            InputCommand::MouseClick { button, double } => {
                let btn = to_enigo_button(&button);
                self.enigo.button(btn, Direction::Click)?;
                if double {
                    self.enigo.button(btn, Direction::Click)?;
                }
            }
            InputCommand::MouseDown { button } => {
                self.enigo.button(to_enigo_button(&button), Direction::Press)?;
            }
            InputCommand::MouseUp { button } => {
                self.enigo.button(to_enigo_button(&button), Direction::Release)?;
            }
            InputCommand::Scroll { dx, dy } => {
                if dy != 0 {
                    self.enigo.scroll(dy, Axis::Vertical)?;
                }
                if dx != 0 {
                    self.enigo.scroll(dx, Axis::Horizontal)?;
                }
            }
            InputCommand::KeyText { text } => {
                self.enigo.text(&text)?;
            }
            InputCommand::KeySpecial { key } => {
                self.enigo.key(to_enigo_key(&key), Direction::Click)?;
            }
            InputCommand::KeyCombo { modifiers, key } => {
                // Press modifiers
                for m in &modifiers {
                    self.enigo.key(modifier_to_key(m), Direction::Press)?;
                }
                // Press the main key
                if key.len() == 1 {
                    self.enigo.text(&key)?;
                } else {
                    // Try parsing as special key name
                    self.enigo.text(&key)?;
                }
                // Release modifiers in reverse
                for m in modifiers.iter().rev() {
                    self.enigo.key(modifier_to_key(m), Direction::Release)?;
                }
            }
        }
        Ok(())
    }
}

fn to_enigo_button(btn: &MouseButton) -> Button {
    match btn {
        MouseButton::Left => Button::Left,
        MouseButton::Right => Button::Right,
        MouseButton::Middle => Button::Middle,
    }
}

fn to_enigo_key(key: &SpecialKey) -> Key {
    match key {
        SpecialKey::Enter => Key::Return,
        SpecialKey::Tab => Key::Tab,
        SpecialKey::Escape => Key::Escape,
        SpecialKey::Backspace => Key::Backspace,
        SpecialKey::Delete => Key::Delete,
        SpecialKey::Up => Key::UpArrow,
        SpecialKey::Down => Key::DownArrow,
        SpecialKey::Left => Key::LeftArrow,
        SpecialKey::Right => Key::RightArrow,
        SpecialKey::Home => Key::Home,
        SpecialKey::End => Key::End,
        SpecialKey::PageUp => Key::PageUp,
        SpecialKey::PageDown => Key::PageDown,
        SpecialKey::F1 => Key::F1,
        SpecialKey::F2 => Key::F2,
        SpecialKey::F3 => Key::F3,
        SpecialKey::F4 => Key::F4,
        SpecialKey::F5 => Key::F5,
        SpecialKey::F6 => Key::F6,
        SpecialKey::F7 => Key::F7,
        SpecialKey::F8 => Key::F8,
        SpecialKey::F9 => Key::F9,
        SpecialKey::F10 => Key::F10,
        SpecialKey::F11 => Key::F11,
        SpecialKey::F12 => Key::F12,
    }
}

fn modifier_to_key(m: &Modifier) -> Key {
    match m {
        Modifier::Ctrl => Key::Control,
        Modifier::Alt => Key::Alt,
        Modifier::Shift => Key::Shift,
        Modifier::Meta => Key::Meta,
    }
}
