use dominator::{clone, events, html};
use futures_signals::signal::Mutable;
use js_sys::futures::JsFuture;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlTextAreaElement, window};

use kphis_model::timer::Timeout;
use kphis_ui_component::order::InsertTextAreaButton;

use crate::replace_body;

#[wasm_bindgen_test]
async fn test_button_to_textarea_result() {
    
    let value_mutable = Mutable::new(String::new());

    let dom = html!("div", {
        .children([
            html!("textarea" => HtmlTextAreaElement, {
                .attr("id", "test_textarea")
                .prop_signal("value", value_mutable.signal_cloned())
            }),
            html!("button", {
                .attr("type", "button")
                .attr("id", "test_button")
                .event(clone!(value_mutable => move |_:events::Click| {
                    if let Some(textarea) = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| {
                        elm.dyn_into::<HtmlTextAreaElement>().ok()
                    }) {
                        let button = InsertTextAreaButton {
                            is_new: true,
                            word_type: String::from("note"),
                            separator: String::from(" "),
                            word: String::from("english  text"),
                            minus_from_end: 5,
                            id: None,
                        };
                        let (new_text, new_pos) = button.button_to_textarea_result(&value_mutable.lock_ref(), textarea.selection_start().unwrap().unwrap() as usize);
                        value_mutable.set(new_text);
                        // set cursor position and focus to element
                        let focus = Timeout::new(0, move || {
                            textarea.set_selection_range(new_pos, new_pos).unwrap();
                        });
                        focus.forget();
                    }
                }))
            }),
        ]) 
    });
    replace_body(dom).await;

    let textarea = window().unwrap().document().unwrap().get_element_by_id("test_textarea").and_then(|elm| {
        elm.dyn_into::<HtmlTextAreaElement>().ok()
    }).unwrap();
    let button = window().unwrap().document().unwrap().get_element_by_id("test_button").and_then(|elm| {
        elm.dyn_into::<HtmlElement>().ok()
    }).unwrap();

    assert_eq!(value_mutable.get_cloned(), String::new());
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 0);

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("english  text"));
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 8);

    button.click();
    // Yield execution time to the browser!
    JsFuture::from(js_sys::Promise::resolve(&JsValue::null())).await.unwrap();
    assert_eq!(value_mutable.get_cloned(), String::from("english english  text text"));
    assert_eq!(textarea.selection_start().unwrap().unwrap(), 16);
}
