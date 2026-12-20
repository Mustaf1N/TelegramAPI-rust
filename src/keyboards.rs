use crate::types::*;

pub fn inline_button(
    text: impl Into<String>,
    callback_data: impl Into<String>,
) -> InlineKeyboardButton {
    InlineKeyboardButton {
        text: text.into(),
        callback_data: Some(callback_data.into()),
        ..Default::default()
    }
}

pub fn url_button(text: impl Into<String>, url: impl Into<String>) -> InlineKeyboardButton {
    InlineKeyboardButton {
        text: text.into(),
        url: Some(url.into()),
        ..Default::default()
    }
}

pub fn contact_button(text: impl Into<String>) -> KeyboardButton {
    KeyboardButton {
        text: text.into(),
        request_contact: Some(true),
        ..Default::default()
    }
}

pub fn location_button(text: impl Into<String>) -> KeyboardButton {
    KeyboardButton {
        text: text.into(),
        request_location: Some(true),
        ..Default::default()
    }
}

#[derive(Debug, Clone, Default)]
pub struct InlineKeyboardBuilder {
    rows: Vec<Vec<InlineKeyboardButton>>,
}

impl InlineKeyboardBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button(mut self, text: impl Into<String>, callback_data: impl Into<String>) -> Self {
        let button = inline_button(text, callback_data);
        match self.rows.last_mut() {
            Some(row) => row.push(button),
            None => self.rows.push(vec![button]),
        }
        self
    }

    pub fn url_button(mut self, text: impl Into<String>, url: impl Into<String>) -> Self {
        let button = url_button(text, url);
        match self.rows.last_mut() {
            Some(row) => row.push(button),
            None => self.rows.push(vec![button]),
        }
        self
    }

    pub fn row(mut self, buttons: Vec<InlineKeyboardButton>) -> Self {
        if !buttons.is_empty() {
            self.rows.push(buttons);
        }
        self
    }

    pub fn new_row(mut self) -> Self {
        if self.rows.last().map(|row| !row.is_empty()).unwrap_or(false) {
            self.rows.push(Vec::new());
        }
        self
    }

    pub fn adjust(mut self, sizes: &[usize]) -> Self {
        if sizes.is_empty() || sizes.iter().all(|size| *size == 0) {
            return self;
        }
        let buttons: Vec<InlineKeyboardButton> = self.rows.into_iter().flatten().collect();
        self.rows = Vec::new();
        let mut index = 0usize;
        let mut step = 0usize;
        while index < buttons.len() {
            let size = sizes[step % sizes.len()].max(1);
            let end = (index + size).min(buttons.len());
            self.rows.push(buttons[index..end].to_vec());
            index = end;
            step += 1;
        }
        self
    }

    pub fn build(self) -> InlineKeyboardMarkup {
        InlineKeyboardMarkup {
            inline_keyboard: self
                .rows
                .into_iter()
                .filter(|row| !row.is_empty())
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ReplyKeyboardBuilder {
    rows: Vec<Vec<KeyboardButton>>,
    resize: Option<bool>,
    one_time: Option<bool>,
    placeholder: Option<String>,
}

impl ReplyKeyboardBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn button(mut self, text: impl Into<String>) -> Self {
        let button = KeyboardButton {
            text: text.into(),
            ..Default::default()
        };
        match self.rows.last_mut() {
            Some(row) => row.push(button),
            None => self.rows.push(vec![button]),
        }
        self
    }

    pub fn contact_button(mut self, text: impl Into<String>) -> Self {
        let button = contact_button(text);
        match self.rows.last_mut() {
            Some(row) => row.push(button),
            None => self.rows.push(vec![button]),
        }
        self
    }

    pub fn location_button(mut self, text: impl Into<String>) -> Self {
        let button = location_button(text);
        match self.rows.last_mut() {
            Some(row) => row.push(button),
            None => self.rows.push(vec![button]),
        }
        self
    }

    pub fn row(mut self, buttons: Vec<KeyboardButton>) -> Self {
        if !buttons.is_empty() {
            self.rows.push(buttons);
        }
        self
    }

    pub fn new_row(mut self) -> Self {
        if self.rows.last().map(|row| !row.is_empty()).unwrap_or(false) {
            self.rows.push(Vec::new());
        }
        self
    }

    pub fn adjust(mut self, sizes: &[usize]) -> Self {
        if sizes.is_empty() || sizes.iter().all(|size| *size == 0) {
            return self;
        }
        let buttons: Vec<KeyboardButton> = self.rows.into_iter().flatten().collect();
        self.rows = Vec::new();
        let mut index = 0usize;
        let mut step = 0usize;
        while index < buttons.len() {
            let size = sizes[step % sizes.len()].max(1);
            let end = (index + size).min(buttons.len());
            self.rows.push(buttons[index..end].to_vec());
            index = end;
            step += 1;
        }
        self
    }

    pub fn resize(mut self, value: bool) -> Self {
        self.resize = Some(value);
        self
    }

    pub fn one_time(mut self, value: bool) -> Self {
        self.one_time = Some(value);
        self
    }

    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = Some(text.into());
        self
    }

    pub fn build(self) -> ReplyKeyboardMarkup {
        ReplyKeyboardMarkup {
            keyboard: self
                .rows
                .into_iter()
                .filter(|row| !row.is_empty())
                .collect(),
            resize_keyboard: self.resize,
            one_time_keyboard: self.one_time,
            input_field_placeholder: self.placeholder,
            is_persistent: None,
        }
    }
}
