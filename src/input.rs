use crate::traits::InputProvider;
use anyhow::Result;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

pub struct InputManager {}

impl Default for InputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl InputManager {
    pub fn new() -> Self {
        Self {}
    }
}

impl InputProvider for InputManager {
    fn mouse_click(&self, x: i32, y: i32, button: &str) -> Result<()> {
        unsafe {
            let width = GetSystemMetrics(SM_CXSCREEN);
            let height = GetSystemMetrics(SM_CYSCREEN);
            let inputs = generate_mouse_click_inputs(x, y, button, width, height);
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
            Ok(())
        }
    }

    fn type_text(&self, text: &str) -> Result<()> {
        unsafe {
            for c in text.chars() {
                let inputs = generate_key_inputs(c);
                SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
            }
            Ok(())
        }
    }
}

pub fn generate_mouse_click_inputs(
    x: i32,
    y: i32,
    button: &str,
    width: i32,
    height: i32,
) -> [INPUT; 3] {
    let normalized_x = if width > 0 { (x * 65535) / width } else { 0 };
    let normalized_y = if height > 0 { (y * 65535) / height } else { 0 };

    let mut inputs = [INPUT::default(); 3];

    inputs[0].r#type = INPUT_MOUSE;
    inputs[0].Anonymous.mi = MOUSEINPUT {
        dx: normalized_x,
        dy: normalized_y,
        dwFlags: MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE,
        ..Default::default()
    };

    let (down, up) = match button {
        "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
    };

    inputs[1].r#type = INPUT_MOUSE;
    inputs[1].Anonymous.mi = MOUSEINPUT {
        dwFlags: MOUSEEVENTF_ABSOLUTE | down,
        ..Default::default()
    };

    inputs[2].r#type = INPUT_MOUSE;
    inputs[2].Anonymous.mi = MOUSEINPUT {
        dwFlags: MOUSEEVENTF_ABSOLUTE | up,
        ..Default::default()
    };

    inputs
}

pub fn generate_key_inputs(c: char) -> [INPUT; 2] {
    let mut inputs = [INPUT::default(); 2];

    let vk = match c {
        '\n' | '\r' => Some(VK_RETURN),
        '\t' => Some(VK_TAB),
        _ => None,
    };

    if let Some(vk_code) = vk {
        inputs[0].r#type = INPUT_KEYBOARD;
        inputs[0].Anonymous.ki = KEYBDINPUT {
            wVk: vk_code,
            ..Default::default()
        };

        inputs[1].r#type = INPUT_KEYBOARD;
        inputs[1].Anonymous.ki = KEYBDINPUT {
            wVk: vk_code,
            dwFlags: KEYEVENTF_KEYUP,
            ..Default::default()
        };
    } else {
        inputs[0].r#type = INPUT_KEYBOARD;
        inputs[0].Anonymous.ki = KEYBDINPUT {
            wScan: c as u16,
            dwFlags: KEYEVENTF_UNICODE,
            ..Default::default()
        };

        inputs[1].r#type = INPUT_KEYBOARD;
        inputs[1].Anonymous.ki = KEYBDINPUT {
            wScan: c as u16,
            dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
            ..Default::default()
        };
    }

    inputs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_logic() {
        unsafe {
            let inputs_left = generate_mouse_click_inputs(10, 20, "left", 100, 200);
            assert_eq!(inputs_left.len(), 3);
            assert_eq!(inputs_left[0].Anonymous.mi.dx, (10 * 65535) / 100);
            assert_eq!(inputs_left[0].Anonymous.mi.dy, (20 * 65535) / 200);

            let inputs_right = generate_mouse_click_inputs(50, 60, "right", 100, 100);
            assert_eq!(inputs_right.len(), 3);
            assert_eq!(
                inputs_right[1].Anonymous.mi.dwFlags,
                MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_RIGHTDOWN
            );
            assert_eq!(
                inputs_right[2].Anonymous.mi.dwFlags,
                MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_RIGHTUP
            );

            let inputs_middle = generate_mouse_click_inputs(0, 0, "middle", 100, 100);
            assert_eq!(inputs_middle.len(), 3);
            assert_eq!(
                inputs_middle[1].Anonymous.mi.dwFlags,
                MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MIDDLEDOWN
            );
            assert_eq!(
                inputs_middle[2].Anonymous.mi.dwFlags,
                MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MIDDLEUP
            );

            let inputs_zero = generate_mouse_click_inputs(10, 10, "left", 0, 0);
            assert_eq!(inputs_zero[0].Anonymous.mi.dx, 0);
            assert_eq!(inputs_zero[0].Anonymous.mi.dy, 0);

            let keys = generate_key_inputs('a');
            assert_eq!(keys.len(), 2);
            assert_eq!(keys[0].Anonymous.ki.wScan, 'a' as u16);
            assert_eq!(keys[0].Anonymous.ki.dwFlags, KEYEVENTF_UNICODE);
            assert_eq!(
                keys[1].Anonymous.ki.dwFlags,
                KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
            );

            let manager = InputManager::default();
            let _ = manager.mouse_click(0, 0, "left");
            let _ = manager.type_text("test");
        }
    }
}
