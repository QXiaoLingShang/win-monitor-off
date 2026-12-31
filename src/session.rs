//! 等待 Windows 确认熄屏，恢复原有超时后继续保持系统运行，直到唤醒或挂起。
use crate::{
    power::Awake,
    recovery::{self, Temporary},
    window::{last_input, Event, Window},
    Result,
};
use std::time::{Duration, Instant};

const CONFIRM: Duration = Duration::from_secs(10);

#[derive(PartialEq, Debug)]
enum Action {
    Wait,
    Restore,
    End,
    Failed,
}

fn action(waiting_for_off: bool, event: Event) -> Action {
    match event {
        Event::Input | Event::Quit | Event::Suspend => Action::End,
        Event::Off if waiting_for_off => Action::Restore,
        Event::On if !waiting_for_off => Action::End,
        Event::Timeout => Action::Failed,
        _ => Action::Wait,
    }
}

pub fn run() -> Result<()> {
    recovery::restore()?;
    let baseline = last_input()?;
    let window = Window::new()?;
    let _awake = Awake::request()?;
    if last_input()? != baseline {
        return Ok(());
    }
    let mut change = Some(Temporary::begin()?);
    let deadline = Instant::now() + CONFIRM;
    loop {
        // 注册时可能先收到当前亮屏状态，只有确认关屏后收到亮屏消息才结束。
        let waiting = change.is_some();
        let event = if waiting && last_input()? != baseline {
            Event::Input
        } else {
            window.next(waiting.then_some(deadline))?
        };
        let next = action(waiting, event);
        if next == Action::Wait {
            continue;
        }
        if let Some(transaction) = change.take() {
            transaction.finish()?;
        }
        match next {
            Action::End => return Ok(()),
            Action::Failed => return Err(
                "10 秒内未收到 Windows 的熄屏确认，已恢复显示超时。请检查是否有应用阻止屏幕关闭。"
                    .into(),
            ),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_before_and_after_display_off() {
        for waiting in [true, false] {
            assert_eq!(action(waiting, Event::Input), Action::End);
            assert_eq!(action(waiting, Event::Suspend), Action::End);
            assert_eq!(action(waiting, Event::Quit), Action::End);
        }
    }

    #[test]
    fn restore_on_confirmation_then_wait_for_wake() {
        assert_eq!(action(true, Event::On), Action::Wait);
        assert_eq!(action(true, Event::Timeout), Action::Failed);
        assert_eq!(action(true, Event::Off), Action::Restore);
        assert_eq!(action(false, Event::Off), Action::Wait);
        assert_eq!(action(false, Event::On), Action::End);
    }
}
