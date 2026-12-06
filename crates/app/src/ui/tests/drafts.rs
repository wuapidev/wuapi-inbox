//! What is written in a chat and not sent stays with that chat: every
//! conversation has a draft of its own.

use super::social::open_chat;
use super::*;
use crate::ui::message_actions::Compose;
use client_provider::{AccountId, ChatId};

/// The first number's first two chats, with the first one open.
fn two_chats(cx: &mut TestAppContext) -> (Harness, AccountId, ChatId, ChatId) {
    let harness = open(cx, ShellOptions::default());
    let account = harness.engine.store().accounts().unwrap()[0].id.clone();
    let chats = harness.engine.store().chats(&account, None).unwrap();
    let (one, two) = (chats[0].id.clone(), chats[1].id.clone());
    open_chat(&harness, cx, &one);
    (harness, account, one, two)
}

/// Types into the conversation's composer, as the keyboard would.
fn type_in(harness: &Harness, cx: &mut TestAppContext, text: &str) {
    let composer = cx.update(|cx| harness.shell.read(cx).composer.clone());
    let field: ElementId = ("input", composer.entity_id()).into();
    cx.update_window(harness.window.into(), |_, window, cx| {
        window.click(field, cx);
        window.input(text, cx);
    })
    .unwrap();
    cx.run_until_parked();
}

fn composer_text(harness: &Harness, cx: &mut TestAppContext) -> String {
    cx.update(|cx| harness.shell.read(cx).composer.read(cx).value().to_string())
}

fn compose(harness: &Harness, cx: &mut TestAppContext) -> Compose {
    cx.update(|cx| harness.shell.read(cx).acting.compose.clone())
}

#[gpui_kit::test]
fn each_chat_keeps_what_was_written_in_it(cx: &mut TestAppContext) {
    let (harness, _, one, two) = two_chats(cx);
    type_in(&harness, cx, "for the first");

    // Another chat starts empty, and is written in on its own.
    open_chat(&harness, cx, &two);
    assert_eq!(composer_text(&harness, cx), "");
    type_in(&harness, cx, "for the second");

    open_chat(&harness, cx, &one);
    assert_eq!(composer_text(&harness, cx), "for the first");
    open_chat(&harness, cx, &two);
    assert_eq!(composer_text(&harness, cx), "for the second");

    // Typing goes on at the end of what came back.
    type_in(&harness, cx, ", and more");
    assert_eq!(composer_text(&harness, cx), "for the second, and more");
}

#[gpui_kit::test]
fn closing_the_chat_keeps_its_draft_for_when_it_is_opened_again(cx: &mut TestAppContext) {
    let (harness, _, one, _) = two_chats(cx);
    type_in(&harness, cx, "half a thought");

    cx.update(|cx| harness.shell.update(cx, |shell, cx| shell.close_chat(cx)));
    harness.settle(cx);
    assert_eq!(composer_text(&harness, cx), "");

    open_chat(&harness, cx, &one);
    assert_eq!(composer_text(&harness, cx), "half a thought");
}

#[gpui_kit::test]
fn a_sent_message_leaves_no_draft_behind(cx: &mut TestAppContext) {
    let (harness, _, one, two) = two_chats(cx);
    type_in(&harness, cx, "sent at once");
    cx.update_window(harness.window.into(), |_, window, cx| {
        window.press("enter", cx)
    })
    .unwrap();
    cx.run_until_parked();

    open_chat(&harness, cx, &two);
    open_chat(&harness, cx, &one);
    assert_eq!(composer_text(&harness, cx), "");
}

#[gpui_kit::test]
fn a_reply_under_way_stays_with_its_chat(cx: &mut TestAppContext) {
    let (harness, account, one, two) = two_chats(cx);
    let message = harness
        .engine
        .store()
        .messages(&account, &one, 1)
        .unwrap()
        .pop()
        .expect("the first chat has messages")
        .message;
    cx.update(|cx| {
        harness.shell.update(cx, |shell, _| {
            shell.acting.compose = Compose::Reply(Box::new(message.clone()));
        })
    });
    type_in(&harness, cx, "about that");

    open_chat(&harness, cx, &two);
    assert_eq!(compose(&harness, cx), Compose::New);
    assert_eq!(composer_text(&harness, cx), "");

    open_chat(&harness, cx, &one);
    assert_eq!(compose(&harness, cx), Compose::Reply(Box::new(message)));
    assert_eq!(composer_text(&harness, cx), "about that");
}

#[gpui_kit::test]
fn an_edit_under_way_is_given_up_not_kept(cx: &mut TestAppContext) {
    let (harness, account, one, two) = two_chats(cx);
    type_in(&harness, cx, "a draft of its own");
    let message = harness
        .engine
        .store()
        .messages(&account, &one, 1)
        .unwrap()
        .pop()
        .unwrap()
        .message;
    // An edit puts the message's text in the composer, over the draft.
    cx.update(|cx| {
        harness.shell.update(cx, |shell, _| {
            shell.acting.compose = Compose::Edit(Box::new(message));
        })
    });

    open_chat(&harness, cx, &two);
    assert_eq!(composer_text(&harness, cx), "");
    open_chat(&harness, cx, &one);
    assert_eq!(compose(&harness, cx), Compose::New);
    assert_eq!(composer_text(&harness, cx), "");
}
