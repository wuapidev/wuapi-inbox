//! What was written in a chat and not sent stays with that chat.
//!
//! There is one composer for every conversation: when a chat is left, what
//! it holds (the text, the people picked in it, the message it answers) is
//! kept under that chat, and the composer is emptied; when a chat is
//! opened, what was kept for it comes back. An edit under way is not kept:
//! leaving gives it up, as Escape does.
//!
//! The drafts live as long as the window. The composer's text can only be
//! set with the window at hand; where a chat is opened or left without it,
//! the text is put in at the next frame (`Shell::fill_pending_composer`).

use super::message_actions::Compose;
use super::shell::Shell;
use crate::mentioning::Picked;
use client_provider::{AccountId, ChatId};
use gpui_kit::{Context, Window};
use std::collections::HashMap;

/// What a chat's composer held when the chat was left.
#[derive(Clone, Debug)]
pub(super) struct Draft {
    pub(super) text: String,
    /// The people picked from the list, by the names the text shows.
    pub(super) picked: Vec<Picked>,
    /// The reply under way, if it was one: `Compose::Reply`.
    pub(super) compose: Compose,
}

/// Every chat's draft, by the number it is on and the chat.
#[derive(Default)]
pub(super) struct Drafts {
    kept: HashMap<(AccountId, ChatId), Draft>,
    /// Text for the composer that waits for a window to be put in.
    pending: Option<String>,
}

impl Shell {
    /// What the composer holds now, counting text not yet put in.
    fn composer_text(&self, cx: &Context<Self>) -> String {
        match &self.drafts.pending {
            Some(text) => text.clone(),
            None => self.composer.read(cx).value().to_string(),
        }
    }

    /// Puts `text` in the composer, now when the window is at hand, at the
    /// next frame otherwise. The caret goes after it.
    pub(super) fn fill_composer(
        &mut self,
        text: String,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        match window {
            Some(window) => {
                self.drafts.pending = None;
                put(&self.composer, text, window, cx);
            }
            None => {
                self.drafts.pending = Some(text);
                cx.notify();
            }
        }
    }

    /// Text left waiting for a window, put in. Called from `render`.
    pub(super) fn fill_pending_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = self.drafts.pending.take() {
            put(&self.composer, text, window, cx);
        }
    }

    /// The open chat is being left: what its composer holds is kept for
    /// it, and the composer is emptied for whatever comes next. Call it
    /// before the chat, the reply under way or the people picked are
    /// let go.
    pub(super) fn keep_draft(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let Some(open) = &self.open else { return };
        let key = (open.chat.account_id.clone(), open.chat.id.clone());
        let text = self.composer_text(cx);
        let compose = match &self.acting.compose {
            // An edit's text is the message's, not a draft.
            Compose::Edit(_) => None,
            other => Some(other.clone()),
        };
        match compose {
            Some(compose) if !text.trim().is_empty() || matches!(compose, Compose::Reply(_)) => {
                let picked = self.mentioning.picked.clone();
                self.drafts.kept.insert(
                    key,
                    Draft {
                        text: text.clone(),
                        picked,
                        compose,
                    },
                );
            }
            _ => {
                self.drafts.kept.remove(&key);
            }
        }
        if !text.is_empty() {
            self.fill_composer(String::new(), window, cx);
        }
    }

    /// The open chat was just opened: what was kept for it comes back
    /// into the composer. Call it after the chat is open and the state of
    /// the one left was cleared.
    pub(super) fn bring_draft(&mut self, window: Option<&mut Window>, cx: &mut Context<Self>) {
        let Some(open) = &self.open else { return };
        let key = (open.chat.account_id.clone(), open.chat.id.clone());
        let Some(draft) = self.drafts.kept.remove(&key) else {
            return;
        };
        self.mentioning.picked = draft.picked;
        self.acting.compose = draft.compose;
        self.fill_composer(draft.text, window, cx);
    }

    /// A message that could not be queued: what was typed goes back to its
    /// chat, into the composer when that chat is open and nothing else was
    /// written since, else into the chat's draft when it has none.
    pub(super) fn give_back_typed(
        &mut self,
        account: AccountId,
        chat: ChatId,
        typed: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_open = self
            .open
            .as_ref()
            .is_some_and(|open| open.chat.account_id == account && open.chat.id == chat);
        if is_open {
            if self.composer_text(cx).is_empty() {
                self.fill_composer(typed, Some(window), cx);
            }
            return;
        }
        self.drafts
            .kept
            .entry((account, chat))
            .or_insert_with(|| Draft {
                text: typed,
                picked: Vec::new(),
                compose: Compose::New,
            });
    }
}

fn put(
    composer: &gpui_kit::Entity<gpui_kit::component::input::TextareaState>,
    text: String,
    window: &mut Window,
    cx: &mut Context<Shell>,
) {
    let end = text.len();
    composer.update(cx, |composer, cx| {
        composer.set_value(text, window, cx);
        composer.set_selected_range(end..end, cx);
    });
}
