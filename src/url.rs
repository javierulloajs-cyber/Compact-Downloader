use core::fmt;


#[derive(PartialEq, Eq)]
pub enum URLState {
    Waiting,
    Done
}

pub struct URL {
    pub direction: String,
    pub state: URLState
}

impl Default for URL {
    fn default() -> Self {
        Self { direction: String::new(), state: URLState::Waiting }
    }
}

impl fmt::Display for URLState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            URLState::Waiting => write!(f, "Status: Waiting"),
            URLState::Done => write!(f, "Status: Done"),
        }
        
    }
}
