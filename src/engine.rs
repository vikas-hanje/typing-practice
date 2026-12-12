use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TestMode {
    Words(usize),
    Timed(u64), // minutes
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TypingState {
    Idle,
    Running,
    Finished,
}

pub struct Engine {
    pub mode: TestMode,
    pub state: TypingState,
    pub target_text: String,
    pub user_input: String,
    pub start_time: Option<Instant>,
    pub end_time: Option<Instant>,
    pub total_chars_typed: usize,
    pub correct_chars_typed: usize,
    pub errors: usize,
}

impl Engine {
    pub fn new(mode: TestMode, target_text: String) -> Self {
        Self {
            mode,
            state: TypingState::Idle,
            target_text,
            user_input: String::new(),
            start_time: None,
            end_time: None,
            total_chars_typed: 0,
            correct_chars_typed: 0,
            errors: 0,
        }
    }

    pub fn start(&mut self) {
        if self.state == TypingState::Idle {
            self.state = TypingState::Running;
            self.start_time = Some(Instant::now());
        }
    }

    pub fn append_target_text(&mut self, more_text: &str) {
        self.target_text.push(' ');
        self.target_text.push_str(more_text);
    }

    pub fn push_char(&mut self, c: char) {
        if self.state == TypingState::Finished {
            return;
        }

        if self.state == TypingState::Idle {
            self.start();
        }

        if self.user_input.len() < self.target_text.len() {
            let Some(target_char) = self
                .target_text
                .chars()
                .nth(self.user_input.chars().count())
            else {
                return;
            };

            if c == target_char {
                self.correct_chars_typed += 1;
            } else {
                self.errors += 1;
            }

            self.user_input.push(c);
            self.total_chars_typed += 1;

            self.check_completion();
        }
    }

    pub fn pop_char(&mut self) {
        if self.state != TypingState::Running {
            return;
        }

        let _ = self.user_input.pop();
    }

    pub fn pop_word(&mut self) {
        if self.state != TypingState::Running || self.user_input.is_empty() {
            return;
        }

        let ends_with_space = self.user_input.ends_with(' ');
        if ends_with_space {
            self.user_input.pop();
        }

        while !self.user_input.is_empty() && !self.user_input.ends_with(' ') {
            self.user_input.pop();
        }
    }

    pub fn check_completion(&mut self) {
        let is_finished = match self.mode {
            TestMode::Words(_) => self.user_input.len() >= self.target_text.len(),
            TestMode::Timed(mins) => {
                if let Some(start) = self.start_time {
                    start.elapsed() >= Duration::from_secs(mins * 60)
                } else {
                    false
                }
            }
        };

        if is_finished {
            self.finish();
        }
    }

    pub fn finish(&mut self) {
        if self.state == TypingState::Running {
            self.state = TypingState::Finished;
            self.end_time = Some(Instant::now());
        }
    }

    pub fn elapsed_time(&self) -> Duration {
        match (self.start_time, self.end_time) {
            (Some(start), Some(end)) => end.duration_since(start),
            (Some(start), None) => start.elapsed(),
            _ => Duration::from_secs(0),
        }
    }

    pub fn raw_wpm(&self) -> f64 {
        let elapsed = self.elapsed_time().as_secs_f64() / 60.0;
        if elapsed == 0.0 {
            return 0.0;
        }
        (self.total_chars_typed as f64 / 5.0) / elapsed
    }

    pub fn net_wpm(&self) -> f64 {
        let elapsed = self.elapsed_time().as_secs_f64() / 60.0;
        if elapsed == 0.0 {
            return 0.0;
        }

        let final_correct = self
            .user_input
            .chars()
            .zip(self.target_text.chars())
            .filter(|(u, t)| u == t)
            .count();

        (final_correct as f64 / 5.0) / elapsed
    }

    pub fn accuracy(&self) -> f64 {
        if self.total_chars_typed == 0 {
            return 100.0;
        }
        (self.correct_chars_typed as f64 / self.total_chars_typed as f64) * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_typing_logic() {
        let mut engine = Engine::new(TestMode::Words(2), "hello world".to_string());
        assert_eq!(engine.state, TypingState::Idle);

        engine.push_char('h');
        assert_eq!(engine.state, TypingState::Running);
        assert_eq!(engine.user_input, "h");

        engine.push_char('e');
        engine.push_char('l');
        engine.push_char('l');
        engine.push_char('o');
        assert_eq!(engine.user_input, "hello");
        assert_eq!(engine.correct_chars_typed, 5);

        engine.push_char(' '); // correct
        engine.push_char('x'); // incorrect (should be 'w')
        assert_eq!(engine.errors, 1);
        assert_eq!(engine.total_chars_typed, 7);

        engine.pop_char();
        assert_eq!(engine.user_input, "hello ");

        engine.push_char('w');
        engine.push_char('o');
        engine.push_char('r');
        engine.push_char('l');
        engine.push_char('d');

        assert_eq!(engine.state, TypingState::Finished);
    }

    #[test]
    fn test_pop_word() {
        let mut engine = Engine::new(TestMode::Words(10), "the quick brown fox".to_string());
        engine.push_char('t');
        engine.push_char('h');
        engine.push_char('e');
        engine.push_char(' ');
        engine.push_char('q');
        engine.push_char('u');
        engine.push_char('i');

        engine.pop_word();
        assert_eq!(engine.user_input, "the ");

        engine.push_char('q');
        engine.push_char('u');
        engine.pop_word();
        assert_eq!(engine.user_input, "the ");
    }
}
