use dominator::{clone, events, html};
use futures_signals::signal::Mutable;
use js_sys::futures::JsFuture;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlTextAreaElement, window};

// use kphis_model::timer::Timeout;
use kphis_ui_component::order::InsertTextAreaButton;

use crate::replace_body;

#[wasm_bindgen_test]
async fn test_insert_at_potition_result() {
    let value_mutable = Mutable::new(String::new());
    let pos_mutable = Mutable::new(0);

    let dom = html!("div", {
        .children([
            html!("textarea" => HtmlTextAreaElement, {
                .attr("id", "test_textarea")
                .prop_signal("value", value_mutable.signal_cloned())
            }),
            html!("button", {
                .attr("type", "button")
                .attr("id", "test_button")
                .event(clone!(value_mutable, pos_mutable => move |_:events::Click| {
                    if let Some(textarea) = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| {
                        elm.dyn_into::<HtmlTextAreaElement>().ok()
                    }) {
                        let button = InsertTextAreaButton {
                            is_new: false,
                            word_type: String::from("note"),
                            separator: String::from(" "),
                            word: String::from("+english text"),
                            minus_from_end: 0,
                            id: None,
                        };
                        let (new_text, new_pos) = button.insert_at_position(&value_mutable.lock_ref(), textarea.selection_start().unwrap().unwrap() as usize);
                        textarea.set_value(&new_text);
                        value_mutable.set(new_text);
                        textarea.focus().unwrap();
                        textarea.set_selection_range(new_pos, new_pos).unwrap();

                        pos_mutable.set(new_pos);
                    }
                }))
            }),
        ])
    });
    replace_body(dom).await;

    let textarea = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| elm.dyn_into::<HtmlTextAreaElement>().ok()).unwrap();
    let button = window().unwrap().document().unwrap().get_element_by_id("test_button").and_then(|elm| elm.dyn_into::<HtmlElement>().ok()).unwrap();

    assert_eq!(value_mutable.get_cloned(), String::new());
    assert_eq!(pos_mutable.get(), 0);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 0);

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+english text"));
    assert_eq!(pos_mutable.get(), 13);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 13); // cursor at "+english text|"

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+english text +english text"));
    assert_eq!(pos_mutable.get(), 27);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 27); // cursor at "+english text +english text|"
}

#[wasm_bindgen_test]
async fn test_insert_at_potition_minus() {
    let value_mutable = Mutable::new(String::new());
    let pos_mutable = Mutable::new(0);

    let dom = html!("div", {
        .children([
            html!("textarea" => HtmlTextAreaElement, {
                .attr("id", "test_textarea")
                .prop_signal("value", value_mutable.signal_cloned())
            }),
            html!("button", {
                .attr("type", "button")
                .attr("id", "test_button")
                .event(clone!(value_mutable, pos_mutable => move |_:events::Click| {
                    if let Some(textarea) = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| {
                        elm.dyn_into::<HtmlTextAreaElement>().ok()
                    }) {
                        let button = InsertTextAreaButton {
                            is_new: false,
                            word_type: String::from("note"),
                            separator: String::from(" "),
                            word: String::from("+english text"),
                            minus_from_end: 5,
                            id: None,
                        };
                        let (new_text, new_pos) = button.insert_at_position(&value_mutable.lock_ref(), textarea.selection_start().unwrap().unwrap() as usize);
                        textarea.set_value(&new_text);
                        value_mutable.set(new_text);
                        textarea.focus().unwrap();
                        textarea.set_selection_range(new_pos, new_pos).unwrap();

                        pos_mutable.set(new_pos);
                    }
                }))
            }),
        ])
    });
    replace_body(dom).await;

    let textarea = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| elm.dyn_into::<HtmlTextAreaElement>().ok()).unwrap();
    let button = window().unwrap().document().unwrap().get_element_by_id("test_button").and_then(|elm| elm.dyn_into::<HtmlElement>().ok()).unwrap();

    assert_eq!(value_mutable.get_cloned(), String::new());
    assert_eq!(pos_mutable.get(), 0);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 0);

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+english text"));
    assert_eq!(pos_mutable.get(), 8);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 8); // cursor at "+english| text"

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+english +english text text"));
    assert_eq!(pos_mutable.get(), 17);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 17); // cursor at "+english +english| text text"
}

#[wasm_bindgen_test]
async fn test_insert_at_potition_thai_minus() {
    let value_mutable = Mutable::new(String::new());
    let pos_mutable = Mutable::new(0);

    let dom = html!("div", {
        .children([
            html!("textarea" => HtmlTextAreaElement, {
                .attr("id", "test_textarea")
                .prop_signal("value", value_mutable.signal_cloned())
            }),
            html!("button", {
                .attr("type", "button")
                .attr("id", "test_button")
                .event(clone!(value_mutable, pos_mutable => move |_:events::Click| {
                    if let Some(textarea) = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| {
                        elm.dyn_into::<HtmlTextAreaElement>().ok()
                    }) {
                        let button = InsertTextAreaButton {
                            is_new: false,
                            word_type: String::from("note"),
                            separator: String::from(" "),
                            word: String::from("+ตัวอักษร ที่ไทย"),
                            minus_from_end: 7,
                            id: None,
                        };
                        let (new_text, new_pos) = button.insert_at_position(&value_mutable.lock_ref(), textarea.selection_start().unwrap().unwrap() as usize);
                        textarea.set_value(&new_text);
                        value_mutable.set(new_text);
                        textarea.focus().unwrap();
                        textarea.set_selection_range(new_pos, new_pos).unwrap();

                        pos_mutable.set(new_pos);
                    }
                }))
            }),
        ])
    });
    replace_body(dom).await;

    let textarea = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| elm.dyn_into::<HtmlTextAreaElement>().ok()).unwrap();
    let button = window().unwrap().document().unwrap().get_element_by_id("test_button").and_then(|elm| elm.dyn_into::<HtmlElement>().ok()).unwrap();

    assert_eq!(value_mutable.get_cloned(), String::new());
    assert_eq!(pos_mutable.get(), 0);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 0);

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+ตัวอักษร ที่ไทย"));
    assert_eq!(pos_mutable.get(), 9);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 9); // cursor at "+ตัวอักษร| ที่ไทย"
    assert_eq!(&textarea.value().chars().take(9).collect::<String>(), "+ตัวอักษร");

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("+ตัวอักษร +ตัวอักษร ที่ไทย ที่ไทย"));
    assert_eq!(pos_mutable.get(), 19);
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 19); // cursor at "+ตัวอักษร +ตัวอักษร| ที่ไทย ที่ไทย"
    assert_eq!(&textarea.value().chars().take(19).collect::<String>(), "+ตัวอักษร +ตัวอักษร");
}
