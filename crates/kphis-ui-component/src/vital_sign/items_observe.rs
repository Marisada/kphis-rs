use dominator::{Dom, EventOptions, clone, events, html};
use futures_signals::signal::{Mutable, SignalExt};
use std::rc::Rc;
use time::Date;
use wasm_bindgen_futures::spawn_local;

use kphis_model::vital_sign::VitalSign;
use kphis_ui_app::App;
use kphis_ui_core::{class, doms};
use kphis_util::{
    datetime::datetime_th,
    util::{decimal_rescale, opt_empty_none},
};

use super::{row::full_text, vital_sign_data::VitalSignDataCpn};

pub fn table_heads_observe() -> [Dom; 5] {
    [
        html!("th", {.class("text-center").attr("scope", "col").text("O2RA")}),
        html!("th", {.class("text-center").attr("scope", "col").text("SAT")}),
        html!("th", {.class("text-center").attr("scope", "col").text("O2")}),
        html!("th", {.class("text-center").attr("scope", "col").text("HAD")}),
        html!("th", {.class("text-center").attr("scope", "col").text("OTHER")}),
    ]
}

pub fn search_btns_observe(page: Rc<VitalSignDataCpn>) -> [Dom; 5] {
    [
        VitalSignDataCpn::search_btn("O2RA", "[O2RA]", page.clone()),
        VitalSignDataCpn::search_btn("SAT", "[SAT]", page.clone()),
        VitalSignDataCpn::search_btn("O2", "[O2]", page.clone()),
        VitalSignDataCpn::search_btn("HAD", "[HAD]", page.clone()),
        VitalSignDataCpn::search_btn("OTHER", "[OTHER]", page.clone()),
    ]
}

pub fn render_observe_result(row: Rc<VitalSign>, vs_id: Mutable<u32>, form_rendered: Mutable<bool>, birth_day: Option<Date>, app: Rc<App>) -> Dom {
    let (full_text, _scores) = full_text(row.clone(), birth_day, app.clone());

    let bt = row.bt.map(|d| d.to_string());
    let pr = row.pr.map(|u| u.to_string());
    let rr = row.rr.map(|u| u.to_string());
    let sbp = row.sbp.map(|u| u.to_string());
    let dbp = row.dbp.map(|u| u.to_string());
    let map = row.map.map(|i| i.to_string());

    let sat_room_air = row.sat_room_air.map(|u| u.to_string());
    let sat = row.sat.map(|u| u.to_string());
    let o2 = row.o2_name.clone().map(|o2_name| {
        if o2_name.as_str() == "Tube" {
            let tube_name = row.tube_name.clone().unwrap_or(String::from("Tube"));
            let tube_no = row.tube_no.map(|tubeno| [" ", &decimal_rescale(tubeno, 1).to_string()].concat()).unwrap_or_default();
            let tube_deep = row.tube_mark.map(|tubemark| [" d", &decimal_rescale(tubemark, 1).to_string()].concat()).unwrap_or_default();
            [tube_name, tube_no, tube_deep].concat()
        } else {
            let flow = row.o2_flow.map(|o2flow| [" ", &decimal_rescale(o2flow, 0).to_string(), "LPM"].concat()).unwrap_or_default();
            let fio2 = row.fio2.map(|o2flow| [" ", &decimal_rescale(o2flow, 1).to_string()].concat()).unwrap_or_default();
            [o2_name, flow, fio2].concat()
        }
    });
    let had_name = opt_empty_none(row.had_name.as_ref());

    html!("tr", {
        .class_signal("table-info", vs_id.signal().map(clone!(row => move |n| n == row.vs_id)))
        .children([
            html!("td", {
                .class("text-nowrap")
                .style("cursor","pointer")
                .text(&datetime_th(&row.vs_datetime))
                .attr("title", &[
                    "บันทึกโดย: ", &row.create_opduser_name.clone().unwrap_or_default(),
                    " (", &datetime_th(&row.create_datetime), ")\nแก้ไขล่าสุด: ", &row.update_opduser_name.clone().unwrap_or_default(), " (", &datetime_th(&row.update_datetime), ")"
                ].concat())
            }),
            html!("td", {.class("text-center").text(&bt.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&pr.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&rr.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&sbp.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&dbp.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&map.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&sat_room_air.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&sat.unwrap_or_default())}),
            html!("td", {.class("text-center").text(&o2.unwrap_or_default())}),
            html!("td", {.apply_if(had_name.is_some(), |dom| {
                dom.text(&[&had_name.unwrap_or_default(), " rate ", &row.had_drop.clone().unwrap_or_default()].concat())
            })}),
            html!("td", {.text(&row.other.clone().unwrap_or_default())}),
            html!("td", {
                .style_signal("border-right-color", vs_id.signal().map(clone!(row => move |n| {
                    if n == row.vs_id {
                        "red"
                    } else {
                        "inherit"
                    }
                })))
                .style_signal("border-right-width", vs_id.signal().map(clone!(row => move |n| {
                    if n == row.vs_id {
                        "5px"
                    } else {
                        "inherit"
                    }
                })))
                .class("text-center")
                .child(doms::span_with_tooltip(
                    clone!(app, full_text => move |dom| { dom
                        .child(html!("span", {.style("cursor","copy").text("คัดลอก/อ่าน")}))
                        .event(clone!(app, full_text => move |_: events::Click| {
                            spawn_local(clone!(app, full_text => async move {
                                app.set_clipboard(&full_text).await
                            }));
                        }))
                    }),
                    Some(&full_text),
                    clone!(row => move |dom| { dom
                        .apply_if(row.action_id.is_some(), |d| {
                            d.child(html!("i", {.class(class::FA_ALERT_GOLD)}))
                        })
                    }),
                ))
            }),
        ])
        .event_with_options(&EventOptions::preventable(), clone!(vs_id, form_rendered, row => move |event: events::Click| {
            event.prevent_default();
            vs_id.set(row.vs_id);
            form_rendered.set(false);
        }))
    })
}
