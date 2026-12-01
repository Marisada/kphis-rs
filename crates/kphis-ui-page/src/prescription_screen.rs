use dominator::{Dom, EventOptions, clone, events, html, window_size, with_node};
use futures_signals::{
    map_ref,
    signal::{Mutable, SignalExt, not},
    signal_vec::{MutableVec, SignalVecExt},
};
use std::rc::Rc;
use web_sys::{HtmlButtonElement, HtmlInputElement, HtmlTextAreaElement};

use kphis_model::{
    endpoint::EndPoint,
    fetch::Method,
    prescription::{Medicine, PostalPatch, PrescriptionInfo, PrescriptionScreen, PrescriptionScreenParams, PrescriptionScreenPatch, PrescriptionVn, TelemedPatch, VisitDate},
    route::Route,
    user::permission::Permission,
};
use kphis_ui_app::App;
use kphis_ui_component::{
    lab::LabCmp,
    modal::{lab_history::LabHistory, modal_show_bool_mixins},
};
use kphis_ui_core::{class, doms, mixins};
use kphis_util::{
    datetime::{date_and_time_th_opt_relative, date_th, date_th_relative, datetime_from_opt, datetime_th_relative},
    util::{f64_rescale, opt_zero_none, sanity_dot_space, str_some},
};

/// - GET `EndPoint::PrescrptionScreen`
/// - POST `EndPoint::PrescrptionScreen` (guarded, remove 'รับรายการ' btn)
/// - PATCH `EndPoint::PrescrptionScreen` (guarded, remove 'ตรวจสอบ' and 'จ่ายยา' btn)
/// - GET `EndPoint::LabItem` (LabHistory, guarded, cannot click lab result)
#[derive(Clone, Default)]
pub struct PrescriptionScreenPage {
    allow_search: bool,

    loaded: Mutable<bool>,
    reload_visit: Mutable<bool>,
    changed: Mutable<bool>,

    search_text: Mutable<String>,
    current_date: Mutable<Option<VisitDate>>,

    info: Mutable<Option<Rc<PrescriptionInfo>>>,
    visit: Mutable<Option<Rc<PrescriptionVn>>>,

    is_med_unique: Mutable<bool>,
    current_meds: MutableVec<(Medicine, Vec<Medicine>)>,
    previous_meds: MutableVec<(Medicine, Vec<Medicine>)>,

    telemed_changed: Mutable<bool>,
    telemed_add: Mutable<String>,
    telemed_dose_up: Mutable<String>,
    telemed_dose_down: Mutable<String>,
    telemed_off: Mutable<String>,
    telemed_other: Mutable<String>,

    pharmacy_care_changed: Mutable<bool>,
    pharmacy_care: Mutable<String>,

    lab_history_modal: Mutable<Option<Rc<LabHistory>>>,
    lab_is_last: Mutable<bool>,
    show_last_drug_modal: Mutable<bool>,
}

impl PrescriptionScreenPage {
    pub fn new(search_text: String) -> Rc<Self> {
        Rc::new(Self {
            allow_search: search_text.is_empty(),
            search_text: Mutable::new(search_text),
            ..Default::default()
        })
    }

    fn set_telemed_opt(&self, visit_opt: &Option<PrescriptionVn>) {
        self.telemed_add.set_neq(visit_opt.as_ref().and_then(|visit| visit.telemed_add.clone()).unwrap_or_default());
        self.telemed_dose_up.set_neq(visit_opt.as_ref().and_then(|visit| visit.telemed_dose_up.clone()).unwrap_or_default());
        self.telemed_dose_down.set_neq(visit_opt.as_ref().and_then(|visit| visit.telemed_dose_down.clone()).unwrap_or_default());
        self.telemed_off.set_neq(visit_opt.as_ref().and_then(|visit| visit.telemed_off.clone()).unwrap_or_default());
        self.telemed_other.set_neq(visit_opt.as_ref().and_then(|visit| visit.telemed_other.clone()).unwrap_or_default());
        self.telemed_changed.set_neq(false);
    }

    fn set_telemed(&self, visit: &PrescriptionVn) {
        self.telemed_add.set_neq(visit.telemed_add.clone().unwrap_or_default());
        self.telemed_dose_up.set_neq(visit.telemed_dose_up.clone().unwrap_or_default());
        self.telemed_dose_down.set_neq(visit.telemed_dose_down.clone().unwrap_or_default());
        self.telemed_off.set_neq(visit.telemed_off.clone().unwrap_or_default());
        self.telemed_other.set_neq(visit.telemed_other.clone().unwrap_or_default());
        self.telemed_changed.set_neq(false);
    }

    pub fn set_visit(&self, visit_opt: Option<PrescriptionVn>) {
        if let Some(visit) = visit_opt {
            self.is_med_unique.set(visit.current_meds_has_unique_generic_name());
            let (current_meds, previous_meds) = visit.explode_meds();
            self.current_meds.lock_mut().replace_cloned(current_meds);
            self.previous_meds.lock_mut().replace_cloned(previous_meds);
            self.visit.set(Some(Rc::new(visit)));
        } else {
            self.is_med_unique.set_neq(false);
            self.current_meds.lock_mut().clear();
            self.previous_meds.lock_mut().clear();
            self.visit.set(None);
        }
    }

    fn submit_search(page: Rc<Self>, app: Rc<App>) {
        let search = str_some(&page.search_text.lock_ref());
        if search.is_some() {
            let params = PrescriptionScreenParams { search, ..Default::default() };

            app.async_load(
                true,
                clone!(app, page => async move {
                    // GET `EndPoint::PrescrptionScreen`
                    match PrescriptionScreen::call_api_get(&params, app.state()).await {
                        Ok(screen) => {
                            if screen.info.is_some() {
                                page.current_date.set(screen.info.as_ref().and_then(|info| info.dates.first().cloned()));
                                page.info.set(screen.info.map(Rc::new));
                            }
                            page.set_telemed_opt(&screen.visit);
                            page.pharmacy_care.set(screen.visit.as_ref().and_then(|visit| visit.pharmacy_care.clone()).unwrap_or_default());
                            page.pharmacy_care_changed.set_neq(false);
                            page.lab_is_last.set_neq(true);
                            page.set_visit(screen.visit);
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }),
            );
        }
    }

    fn get_visit(page: Rc<Self>, app: Rc<App>) {
        let vn_opt = page.current_date.lock_ref().as_ref().and_then(|date| date.vn.as_ref().and_then(|s| str_some(s)));
        if vn_opt.is_some() {
            let params = PrescriptionScreenParams { vn: vn_opt, ..Default::default() };

            app.async_load(
                true,
                clone!(app, page => async move {
                    // GET `EndPoint::PrescrptionScreen`
                    match PrescriptionScreen::call_api_get(&params, app.state()).await {
                        Ok(screen) => {
                            page.set_telemed_opt(&screen.visit);
                            page.pharmacy_care.set(screen.visit.as_ref().and_then(|visit| visit.pharmacy_care.clone()).unwrap_or_default());
                            page.pharmacy_care_changed.set_neq(false);
                            // page.lab_is_last.set_neq(false);
                            page.set_visit(screen.visit);
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }),
            );
        }
    }

    fn insert_pharmacist_accept(visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        app.async_load(
            true,
            clone!(app => async move {
                if app.confirm("ยืนยัน บันทึกการรับรายการ ด้วยเวลาปัจจุบัน").await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), ..Default::default() };
                    // POST `EndPoint::PrescrptionScreen`
                    match PrescriptionScreen::call_api_post(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    fn update_pharmacist_check(visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        app.async_load(
            true,
            clone!(app => async move {
                if app.confirm("ยืนยัน บันทึกการตรวจสอบ ด้วยเวลาปัจจุบัน").await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), action: Some(String::from("check")), ..Default::default() };
                    let patcher = PrescriptionScreenPatch::default();
                    // PATCH `EndPoint::PrescrptionScreen`
                    match patcher.call_api_patch(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    fn update_pharmacist_done(visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        app.async_load(
            true,
            clone!(app => async move {
                if app.confirm("ยืนยัน บันทึกการจ่ายยา ด้วยเวลาปัจจุบัน").await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), action: Some(String::from("done")), ..Default::default() };
                    let patcher = PrescriptionScreenPatch::default();
                    // PATCH `EndPoint::PrescrptionScreen`
                    match patcher.call_api_patch(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    fn update_postal(status: bool, visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        let postal = PostalPatch {
            postal_status: Some(if status { String::from("Y") } else { String::from("N") }),
        };
        app.async_load(
            true,
            clone!(app => async move {
                let message = if status {
                    "ยืนยัน ส่งยาทางไปรษณีย์"
                } else {
                    "ยืนยัน ยกเลิกการส่งยาทางไปรษณีย์"
                };
                if app.confirm(message).await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), action: Some(String::from("postal")), ..Default::default() };
                    let mut patcher = PrescriptionScreenPatch::default();
                    patcher.postal = Some(postal);
                    // PATCH `EndPoint::PrescrptionScreen`
                    match patcher.call_api_patch(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    fn update_telemed(visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        let telemed = TelemedPatch {
            telemed_add: str_some(&page.telemed_add.lock_ref()),
            telemed_dose_up: str_some(&page.telemed_dose_up.lock_ref()),
            telemed_dose_down: str_some(&page.telemed_dose_down.lock_ref()),
            telemed_off: str_some(&page.telemed_off.lock_ref()),
            telemed_other: str_some(&page.telemed_other.lock_ref()),
        };
        app.async_load(
            true,
            clone!(app => async move {
                if app.confirm("ยืนยัน บันทึกการให้บริการ Telemed").await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), action: Some(String::from("telemed")), ..Default::default() };
                    let mut patcher = PrescriptionScreenPatch::default();
                    patcher.telemed = Some(telemed);
                    // PATCH `EndPoint::PrescrptionScreen`
                    match patcher.call_api_patch(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    fn update_pharmacy_care(visit: Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) {
        app.async_load(
            true,
            clone!(app => async move {
                if app.confirm("ยืนยัน บันทึก Pharmacy Care").await {
                    let params = PrescriptionScreenParams { vn: visit.vn.clone(), action: Some(String::from("pharmacy-care")), ..Default::default() };
                    let mut patcher = PrescriptionScreenPatch::default();
                    patcher.pharmacy_care = str_some(&page.pharmacy_care.lock_ref());
                    // PATCH `EndPoint::PrescrptionScreen`
                    match patcher.call_api_patch(&params, app.state()).await {
                        Ok(response) => {
                            app.alert_execute_response(&response, async move {
                                page.reload_visit.set_neq(true);
                            }).await;
                        }
                        Err(e) => {
                            app.alert_app_error(&e).await;
                        }
                    }
                }
            }),
        );
    }

    pub fn render(page: Rc<Self>, app: Rc<App>) -> Dom {
        app.set_title("KPHIS - Prescription Screen");
        let allow_patch = (app.has_permission(Permission::IpdPharmacyOrderMainProgramAccess) || app.has_permission(Permission::OpdErPharmacyOrderProgramAccess)) && app.endpoint_is_allow(&Method::PATCH, &EndPoint::PrescrptionScreen, false);

        html!("div", {
            .future(map_ref!(
                let busy = app.loader_is_loading(),
                let loaded = page.loaded.signal() =>
                !busy && !loaded
            ).for_each(clone!(app, page => move |ready| {
                if ready {
                    Self::submit_search(page.clone(), app.clone());
                    page.loaded.set(true);
                }
                async {}
            })))
            .future(map_ref!(
                let busy = app.loader_is_loading(),
                let changed = page.changed.signal() =>
                !busy && *changed
            ).for_each(clone!(app, page => move |ready| {
                if ready {
                    Self::submit_search(page.clone(), app.clone());
                    page.changed.set(false);
                }
                async {}
            })))
            .future(map_ref!(
                let busy = app.loader_is_loading(),
                let reload = page.reload_visit.signal() =>
                !busy && *reload
            ).for_each(clone!(app, page => move |ready| {
                if ready {
                    Self::get_visit(page.clone(), app.clone());
                    page.reload_visit.set(false);
                }
                async {}
            })))
            .child(html!("div", {
                .class(class::CONF_B)
                .child(html!("div", {
                    .class(class::ROW_MY2)
                    .children([
                        html!("div", {
                            .class("col-auto")
                            .child(html!("button", {
                                .attr("type", "button")
                                .class(class::BTN_BLUE)
                                .child(html!("i", {.class(class::FA_L_ARROW)}))
                                .text(" กลับ")
                                .event(clone!(app => move |_: events::Click| {
                                    if app.go_back_else() {
                                        Route::Info.hard_redirect();
                                    }
                                }))
                            }))
                        }),
                        html!("div", {
                            .class("col-auto")
                            .child(html!("h3", {.text("Screen ใบสั่งยา")}))
                        }),
                    ])
                    .apply_if(page.allow_search, |dom| dom
                        .child(html!("div", {
                            .class("col-auto")
                            .child(html!("div", {
                                .class(class::INPUT_GROUP)
                                .class("me-2")
                                .children([
                                    doms::span_group_text("ค้นหา QN/HN/VN/CID"),
                                    html!("input" => HtmlInputElement, {
                                        .attr("type", "text")
                                        .class("form-control")
                                        .focused(true)
                                        .attr("placeholder", "QN(0-9999)/HN/VN/CID")
                                        //.apply(|dom| mixins::string_value(dom, page.search_text.clone(), page.changed.clone()))
                                        .attr("name","search_text")
                                        .prop_signal("value", page.search_text.signal_cloned())
                                        .with_node!(element => {
                                            .event(clone!(page, element => move |_: events::Change| {
                                                page.search_text.set_neq(element.value());
                                                page.changed.set_neq(true);
                                            }))
                                            .event_with_options(&EventOptions::preventable(), clone!(page => move |event: events::KeyDown| {
                                                if event.key() == "Enter" {
                                                    event.prevent_default();
                                                    page.search_text.set_neq(element.value());
                                                    page.changed.set_neq(true);
                                                }
                                            }))
                                        })
                                    }),
                                ])
                                .child(html!("button", {
                                    .attr("type", "button")
                                    .class(class::BTN_L_BLUE)
                                    .text("ค้นหา")
                                    .event(clone!(page => move |_: events::Click| {
                                        page.changed.set_neq(true);
                                    }))
                                }))
                            }))
                        }))
                    )
                    .child_signal(app.loader_is_loading().map(|is_loading| {
                        is_loading.then(|| {
                            html!("div", {
                                .class("col-auto")
                                .child(html!("i",{.class(class::FA_SPIN).style("font-size","38px")}))
                            })
                        })
                    }))
                }))
                .child_signal(page.info.signal_cloned().map(clone!(app, page => move |info_opt| {
                    info_opt.as_ref().map(|info| {
                        html!("div", {
                            .children([
                                html!("div", {
                                    .attr("id","prescription-info-row")
                                    .class(class::ROW_T)
                                    .child(html!("div", {
                                        .style("column-width","480px")
                                        .style("column-gap","8px")
                                        .children([
                                            Self::render_info_patient(info),
                                            Self::render_info_allergy(info),
                                            Self::render_info_note(info),
                                        ])
                                    }))
                                }),
                                html!("div", {
                                    .class(class::ROW_T)
                                    // left panel
                                    .child(html!("div", {
                                        .style("width","220px")
                                        .style_signal("height", window_size().map(clone!(app => move |ws| {
                                            let info_height = if let Some(elm) = app.get_id("prescription-info-row") {
                                                elm.client_height()
                                            } else {
                                                128
                                            };
                                            [&((ws.height as i32).saturating_sub(info_height + 140)).to_string(), "px"].concat()
                                        })))
                                        .style("overflow-y","auto")
                                        .children(info.dates.clone().into_iter().enumerate().map(|(i, visit_date)| {
                                            html!("button", {
                                                .attr("type", "button")
                                                .class(class::BTN_T_W100)
                                                .class_signal("btn-primary", page.current_date.signal_cloned().map(clone!(visit_date => move |opt| opt.as_ref().map(|date| date.vn == visit_date.vn).unwrap_or_default())))
                                                .class_signal("btn-secondary", page.current_date.signal_cloned().map(clone!(visit_date => move |opt| opt.as_ref().map(|date| date.vn != visit_date.vn).unwrap_or(true))))
                                                .apply_if(visit_date.an.is_some(), |dom| dom.class("text-danger"))
                                                .text(&date_and_time_th_opt_relative(&visit_date.vstdate, &visit_date.vsttime))
                                                .event(clone!(page => move |_: events::Click| {
                                                    page.current_date.set(Some(visit_date.clone()));
                                                    page.lab_is_last.set_neq(i == 0);
                                                    page.reload_visit.set_neq(true);
                                                }))
                                            })
                                        }))
                                    }))
                                    // right panel
                                    .child_signal(page.visit.signal_cloned().map(clone!(app, page => move |visit_opt| {
                                        visit_opt.as_ref().map(|visit| {
                                            html!("div", {
                                                .style("width","calc(100vw - 238px)")
                                                .style("column-width","480px")
                                                .style("column-gap","8px")
                                                .children([
                                                    Self::render_visit_hx(visit, page.clone()),
                                                    Self::render_visit_drugs(page.clone(), app.clone()),
                                                    Self::render_drug_interaction(visit),
                                                    Self::render_labs(visit, page.clone(), app.clone()),
                                                    Self::render_visit_message(visit, app.clone()),
                                                    Self::render_visit_action(visit, allow_patch, page.clone(), app.clone()),
                                                    Self::render_visit_postal(visit, allow_patch, page.clone(), app.clone()),
                                                    Self::render_visit_telemed(visit, allow_patch, page.clone(), app.clone()),
                                                    Self::render_pharmacy_care(visit, allow_patch, page.clone(), app.clone()),
                                                ])
                                            })
                                        })
                                    })))
                                }),
                            ])
                        })
                    })
                })))
            }))
            .child_signal(page.show_last_drug_modal.signal().map(clone!(app, page => move |show| {
                show.then(|| Self::render_modal(page.clone(), app.clone()))
            })))
        })
    }

    pub fn render_info_patient(info: &Rc<PrescriptionInfo>) -> Dom {
        let age_y = info.age_y.unwrap_or_default();
        let age_m = info.age_m.unwrap_or_default();
        let age_d = info.age_d.unwrap_or_default();
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .child(html!("div", {
                .class("d-flex")
                .children([
                    doms::patient_image(&info.hn, "90px"),
                    html!("div", {
                        .class("ms-1")
                        .children([
                            html!("div", {
                                .children([
                                    html!("span", {.class("fw-bold").text("HN : ")}),
                                    html!("span", {.text(&info.hn.clone().unwrap_or_default())}),
                                ])
                                .apply(|dom| {
                                    if let Some(cid) = info.cid.as_ref() {
                                        dom.children([
                                            html!("span", {.class("fw-bold").text(" CID : ")}),
                                            html!("span", {.text(cid)}),
                                        ])
                                    } else {
                                        dom
                                    }
                                })
                            }),
                            html!("div", {
                                .class("text-truncate")
                                .text(&info.fullname.clone().unwrap_or_default())
                            }),
                            html!("div", {
                                .child(html!("span", {
                                    .class("me-1")
                                    .text(&info.sex_name.clone().unwrap_or_default())
                                }))
                                .apply(|dom| {
                                    if age_y > 0 {
                                        dom.text(&[&age_y.to_string(), " ปี"].concat())
                                    } else if age_m > 0 {
                                        dom.text(&[&age_m.to_string(), " เดือน ", &age_d.to_string(), " วัน"].concat())
                                    } else {
                                        dom.text(&[&age_d.to_string(), " วัน"].concat())
                                    }
                                })
                                .apply(|dom| {
                                    if let Some(birthday) = &info.birthday {
                                        dom.child(html!("span", {
                                            .class("ms-1")
                                            .text("(เกิด ")
                                            .text(&date_th(&birthday))
                                            .text(")")
                                        }))
                                    } else {
                                        dom
                                    }
                                })
                            }),
                            html!("div", {
                                .children([
                                    html!("span", {.class("fw-bold").text("ที่อยู่ : ")}),
                                    html!("span", {.text(&info.homeaddr.clone().unwrap_or(String::from("ไม่ระบุ")))}),
                                ])
                                .apply(|dom| {
                                    if let Some(hometel) = &info.hometel && !hometel.is_empty() {
                                        dom.children([
                                            html!("span", {.class("fw-bold").text(" โทร : ")}),
                                            html!("span", {.text(&hometel)}),
                                        ])
                                    } else {
                                        dom
                                    }
                                })
                            }),
                        ])
                    }),
                ])
            }))
        })
    }

    pub fn render_info_allergy(info: &Rc<PrescriptionInfo>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {.class("fw-bold").text("ประวัติการแพ้ยา")}),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    .children(info.drug_allergies.iter().map(|allergy| {
                        html!("li", {
                            .class(class::BOLD_RED_L)
                            .text(allergy)
                        })
                    }))
                    .apply_if(info.drug_allergies.is_empty(), |dom| {
                        dom.text("ไม่มีประวัติการแพ้ยา")
                    })
                }),
            ])
        })
    }

    pub fn render_info_note(info: &Rc<PrescriptionInfo>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {.class("fw-bold").text("Note")}),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    .children(info.notes.iter().map(|note| {
                        html!("li", {
                            .text(&note.string())
                        })
                    }))
                    .apply_if(info.notes.is_empty(), |dom| {
                        dom.text("ไม่มี note")
                    })
                }),
            ])
        })
    }

    pub fn render_visit_hx(visit: &Rc<PrescriptionVn>, page: Rc<Self>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("VN : ")}),
                        html!("span", {.text(&visit.vn.clone().unwrap_or_default())}),
                    ])
                    .apply(|dom| {
                        if let Some(an) = visit.an.as_ref() {
                            dom.children([
                                html!("span", {.class("fw-bold").text(" AN : ")}),
                                html!("span", {.text(&an)}),
                            ])
                        } else {
                            dom
                        }
                    })
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("แพทย์ผู้ตรวจ : ")}),
                        html!("span", {.text(&visit.doctor_name.clone().unwrap_or_default())}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("สิทธิการรักษา : ")}),
                        html!("span", {.text(&visit.pttype_name.clone().unwrap_or_default())}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("BW : ")}),
                        html!("span", {.text(&visit.bw.map(|f| f.to_string()).unwrap_or(String::from("-"))).text(" Kg.")}),
                        html!("span", {.class("fw-bold").text(" HT : ")}),
                        html!("span", {.text(&visit.height.map(|f| f.to_string()).unwrap_or(String::from("-"))).text(" Cm.")}),
                        html!("span", {.class("fw-bold").text(" BMI : ")}),
                        html!("span", {.text(&visit.bmi.map(|f| f64_rescale(f, 2).to_string()).unwrap_or(String::from("-")))}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("BT : ")}),
                        html!("span", {.text(&visit.temperature.map(|f| f.to_string()).unwrap_or(String::from("-"))).text("\u{00b0}C")}),
                        html!("span", {.class("fw-bold").text(" BP : ")}),
                        html!("span", {.text(&[visit.bps.map(|f| f.to_string()).unwrap_or(String::from("-")), visit.bpd.map(|f| f.to_string()).unwrap_or(String::from("-"))].join("/")).text(" mmHg.")}),
                    ])
                    .apply(|dom| {
                        if let Some(fbs) = opt_zero_none(visit.fbs) {
                            dom.children([
                                html!("span", {.class("fw-bold").text(" FBS : ")}),
                                html!("span", {.text(&fbs.to_string()).text(" mg/dl")}),
                            ])
                        } else {
                            dom
                        }
                    })
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("CC : ")}),
                        html!("span", {.style("white-space","pre-wrap").text(&visit.cc.clone().unwrap_or_default())}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("HPI : ")}),
                        html!("span", {.style("white-space","pre-wrap").text(&visit.hpi.clone().unwrap_or_default())}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("PE : ")}),
                        html!("span", {.style("white-space","pre-wrap").text(&visit.pe.clone().unwrap_or_default())}),
                    ])
                }),
                html!("div", {
                    .children([
                        html!("span", {.class("fw-bold").text("Diagnosis :")}),
                        html!("ul", {
                            .children(visit.diag.as_ref().map(|concat| {
                                concat.split("\n").map(|dx| {
                                    html!("li", {.text(dx)})
                                }).collect::<Vec<Dom>>()
                            }).unwrap_or_default())
                        })
                    ])
                }),
            ])
            .apply(|dom| {
                if let Some(dchdate) = visit.dchdate.as_ref() {
                    dom.child(html!("div", {
                        .children([
                            html!("span", {.class("fw-bold").text("Discharge : ")}),
                            html!("span", {.style("white-space","pre-wrap").text(&date_th_relative(dchdate))}),
                        ])
                    }))
                } else {
                    dom
                }
            })
            .apply_if(!visit.next_app.is_empty(), |visit_dom| { visit_dom
                .child(html!("div", {
                    .class("col")
                    .child(html!("div", {
                        .children([
                            html!("div", {.class("fw-bold").text("นัดหมาย :")}),
                            html!("ul", {
                                .children(visit.next_app.iter().map(clone!(page => move |next_app| {
                                    let appointment_date = next_app.nextdate.and_then(|nextdate| {
                                        page.info.lock_ref().as_ref().and_then(|info| {
                                            info.dates.iter().find(|date| date.vstdate.map(|d| d == nextdate).unwrap_or_default()).cloned()
                                        })
                                    });
                                    html!("li", {
                                        .text(&next_app.string())
                                        .apply_if(appointment_date.is_some(), |dom| { dom
                                            .style("cursor","pointer")
                                            .child(html!("i", {.class(class::FA_REPLY).class("ms-1")}))
                                            .event(clone!(page => move |_:events::Click| {
                                                page.current_date.set(appointment_date.clone());
                                                page.reload_visit.set_neq(true);
                                            }))
                                        })
                                    })
                                })))
                            }),
                        ])
                    }))
                }))
            })
        })
    }

    pub fn render_visit_drugs(page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .class(class::BOLD_T2)
                    .text("รายการยา")
                    .child_signal(page.is_med_unique.signal().map(|is_unique| {
                        (!is_unique).then(|| {
                            html!("span", {.class("text-danger").text(" (พบรายการยาที่มี generic name ซ้ำกัน)")})
                        })
                    }))
                }),
                html!("div", {
                    // .class("overflow-auto")
                    // .style("height", "40vh")
                    // .style("overflow-y", "auto")
                    .child(html!("table", {
                        .class(class::TABLE_SM_STRIP)
                        .style("cursor","pointer")
                        .children([
                            html!("thead", {
                                .child(html!("tr", {
                                    .children([
                                        html!("th", {.attr("scope", "col").text("#")}),
                                        html!("th", {.attr("scope", "col").text("รายการ")}),
                                        html!("th", {.attr("scope", "col").text("จำนวน")}),
                                        html!("th", {.attr("scope", "col").text("วิธีใช้")}),
                                    ])
                                }))
                            }),
                            html!("tbody", {
                                .children_signal_vec(page.current_meds.signal_vec_cloned().enumerate().map(|(i, (med, prevs))| {
                                    let med_shortlist = med.shortlist();
                                    let (is_new, is_same) = if let Some(last) = prevs.first() {
                                        (false, last.icode == med.icode && last.strength == med.strength && last.shortlist() == med_shortlist)
                                    } else {
                                        (true, false)
                                    };

                                    html!("tr", {
                                        .apply(|dom| {
                                            if is_new {
                                                dom.class("table-info")
                                            } else if is_same {
                                                dom
                                            } else {
                                                dom.class("table-warning")
                                            }
                                        })
                                        .children([
                                            html!("td", {.text(&(i.get().unwrap_or_default() + 1).to_string())}),
                                            html!("td", {
                                                // .class("text-end")
                                                .child(html!("span", {
                                                    .text(&med.med_name())
                                                }))
                                            }),
                                            html!("td", {.text(&med.qty.map(|i| i.to_string()).unwrap_or_default())}),
                                            html!("td", {.text(&sanity_dot_space(&med_shortlist))}),
                                        ])
                                    })
                                }))
                            }),
                        ])
                        .event(clone!(app, page => move |_: events::Click| {
                            page.show_last_drug_modal.set(true);
                            app.show_modal_backdrop();
                        }))
                    }))
                })
            ])
        })
    }

    pub fn render_drug_interaction(visit: &Rc<PrescriptionVn>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {.class(class::BOLD_T2).text("Drug Interaction")}),
                html!("div", {
                    // .class(class::OVFA_CYANS)
                    .child(html!("table", {
                        .class(class::TABLE_SM_STRIP)
                        .children([
                            html!("thead", {
                                .child(html!("tr", {
                                    .children([
                                        html!("th", {.attr("scope", "col").text("#")}),
                                        html!("th", {.attr("scope", "col").text("ชื่อยา 1")}),
                                        html!("th", {.attr("scope", "col").text("ชื่อยา 2")}),
                                        html!("th", {.attr("scope", "col").text("Level")}),
                                        html!("th", {.attr("scope", "col").text("หมายเหตุ")}),
                                    ])
                                }))
                            }),
                            html!("tbody", {
                                .class("table-warning")
                                .children(visit.drug_interactions.iter().enumerate().map(|(i,di)| {
                                    html!("tr", {.children([
                                        html!("td", {.class("text-end").text(&(i+1).to_string())}),
                                        html!("td", {.text(&di.drugname1.clone().unwrap_or_default())}),
                                        html!("td", {.text(&di.drugname2.clone().unwrap_or_default())}),
                                        html!("td", {.class("text-center").text(&di.severity.map(|i| i.to_string()).unwrap_or_default())}),
                                        html!("td", {.style("white-space","pre-wrap").text(&di.note.clone().unwrap_or_default())}),
                                    ])})
                                }))
                            }),
                        ])
                    }))
                }),
            ])
        })
    }

    pub fn render_labs(visit: &Rc<PrescriptionVn>, page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("ul", {
                    .class(class::NAV_PILLS_T)
                    .attr("role", "tablist")
                    .children([
                        html!("li", {
                            .class("nav-item")
                            .child(html!("a", {
                                .class("nav-link")
                                .class_signal("active", page.lab_is_last.signal())
                                .attr("id", "pills-home-tab")
                                .attr("href", "#pills-home")
                                .attr("role", "tab")
                                .attr("aria-controls", "pills-home")
                                .prop_signal("aria-selected", page.lab_is_last.signal().map(|is_last| if is_last {"true"} else {"false"}))
                                .text("LAB ล่าสุด")
                                .event_with_options(&EventOptions::preventable(), clone!(page => move |event: events::Click| {
                                    event.prevent_default();
                                    page.lab_is_last.set_neq(true);
                                }))
                            }))
                        }),
                        html!("li", {
                            .class("nav-item")
                            .child(html!("a", {
                                .class("nav-link")
                                .class_signal("active", not(page.lab_is_last.signal()))
                                .attr("id", "pills-profile-tab")
                                .attr("href", "#pills-profile")
                                .attr("role", "tab")
                                .attr("aria-controls", "pills-profile")
                                .prop_signal("aria-selected", page.lab_is_last.signal().map(|is_last| if is_last {"false"} else {"true"}))
                                .text("LAB ของ Visit")
                                .event_with_options(&EventOptions::preventable(), clone!(page => move |event: events::Click| {
                                    event.prevent_default();
                                    page.lab_is_last.set_neq(false);
                                }))
                            }))
                        }),
                    ])
                }),
                html!("div", {
                    .class("tab-content")
                    .child_signal(page.lab_is_last.signal().map(clone!(app, page, visit => move |last| {
                        if last {
                            Some(html!("div", {
                                .attr("role", "tabpanel")
                                .attr("aria-labelledby", "pills-home-tab")
                                // .style("height", "calc(100vh - 590px)")"
                                // .style("overflow-y", "auto")
                                .child(html!("table", {
                                    .class(class::TABLE_SM_STRIP)
                                    .children([
                                        html!("thead", {
                                            .child(html!("tr", {
                                                .children([
                                                    html!("th", {.class("text-center").attr("scope", "col").text("LAB")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("ผล")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("LAB")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("ผล")}),
                                                ])
                                            }))
                                        }),
                                        html!("tbody", {
                                            .children_signal_vec(page.info.signal_cloned().map(clone!(app, page => move |opt| opt.as_ref().map(|info| {
                                                info.last_labs.chunks(2).map(|tuple| {
                                                    html!("tr", {
                                                        .children(tuple.iter().flat_map(|lab| {
                                                            let cmp = if let (Some(prev), Some(normal)) = (&lab.lab_order_result, &lab.lab_items_normal_value) {
                                                                LabCmp::new(prev, normal)
                                                            } else {
                                                                LabCmp::Normal
                                                            };
                                                            [
                                                                html!("td", {
                                                                    .child(html!("span", {.class("fw-bold").text(&lab.lab_name)}))
                                                                    .apply(|dom| {
                                                                        if let Some(lab_items_normal_value) = lab.lab_items_normal_value.as_ref() {
                                                                            dom.child(html!("span", {
                                                                                .class("small")
                                                                                .text(&[" (", lab_items_normal_value, ")"].concat())
                                                                            }))
                                                                        } else {
                                                                            dom
                                                                        }
                                                                    })
                                                                }),
                                                                html!("td", {
                                                                    .class("text-end")
                                                                    .child(html!("span", {
                                                                        .class("fw-bold")
                                                                        .apply(|dom| if matches!(cmp, LabCmp::Normal) {
                                                                            dom.class("text-primary")
                                                                        } else {
                                                                            dom.class("text-danger")
                                                                        })
                                                                        .text(&lab.lab_order_result.clone().unwrap_or(String::from("-")))
                                                                    }))
                                                                    .apply_if(matches!(cmp, LabCmp::High), |dom| { dom
                                                                        .child(html!("span", {
                                                                            .class(class::BOLD_RED)
                                                                            .text(" H")
                                                                        }))
                                                                    })
                                                                    .apply_if(matches!(cmp, LabCmp::Low), |dom| { dom
                                                                        .child(html!("span", {
                                                                            .class(class::BOLD_RED)
                                                                            .text(" L")
                                                                        }))
                                                                    })
                                                                    .child(html!("span",{.class("small").text(&lab.order_date.map(|date| [" (",&date_th_relative(&date),")"].concat()).unwrap_or_default())}))
                                                                    .apply(|dom| {
                                                                        if app.endpoint_is_allow(&Method::GET, &EndPoint::LabItem, false)
                                                                            && lab.lab_order_result.is_some()
                                                                            && lab.lab_name.as_str() != "CrCl"
                                                                        {
                                                                            dom.style("cursor","pointer")
                                                                            .event(clone!(app, page, lab, info => move |_:events::Click| {
                                                                                if let (Some(hn), Some(lab_items_code)) = (&info.hn, opt_zero_none(lab.lab_items_code)) {
                                                                                    let lab_history_modal = LabHistory::new(
                                                                                        Mutable::new(hn.to_owned()),
                                                                                        lab_items_code,
                                                                                        &lab.lab_items_name_ref,
                                                                                        &lab.lab_items_unit,
                                                                                        &lab.lab_order_number,
                                                                                    );
                                                                                    page.lab_history_modal.set(Some(lab_history_modal));
                                                                                    app.show_modal_backdrop();
                                                                                }
                                                                            }))
                                                                        } else {
                                                                            dom.style("cursor","default")
                                                                        }
                                                                    })
                                                                }),
                                                            ]
                                                        }))
                                                    })
                                                }).collect::<Vec<Dom>>()
                                            }).unwrap_or_default())).to_signal_vec())
                                        }),
                                    ])
                                }))
                            }))
                        } else {
                            Some(html!("div", {
                                .attr("role", "tabpanel")
                                .attr("aria-labelledby", "pills-profile-tab")
                                // .style("height", "calc(100vh - 590px)")
                                // .style("overflow-y", "auto")
                                .child(html!("table", {
                                    .class(class::TABLE_SM_STRIP)
                                    .children([
                                        html!("thead", {
                                            .child(html!("tr", {
                                                .children([
                                                    html!("th", {.class("text-center").attr("scope", "col").text("LAB")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("ผล")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("LAB")}),
                                                    html!("th", {.class("text-center").attr("scope", "col").text("ผล")}),
                                                ])
                                            }))
                                        }),
                                        html!("tbody", {
                                            .children(visit.labs.chunks(2).map(|tuple| {
                                                html!("tr", {
                                                    .children(tuple.iter().flat_map(|lab| {
                                                        let cmp = if let (Some(prev), Some(normal)) = (&lab.lab_order_result, &lab.lab_items_normal_value) {
                                                            LabCmp::new(prev, normal)
                                                        } else {
                                                            LabCmp::Normal
                                                        };
                                                        [
                                                            html!("td", {
                                                                .child(html!("span", {.class("fw-bold").text(&lab.lab_name)}))
                                                                .apply(|dom| {
                                                                    if let Some(lab_items_normal_value) = lab.lab_items_normal_value.as_ref() {
                                                                        dom.child(html!("span", {
                                                                            .class("small")
                                                                            .text(&[" (", lab_items_normal_value, ")"].concat())
                                                                        }))
                                                                    } else {
                                                                        dom
                                                                    }
                                                                })
                                                            }),
                                                            html!("td", {
                                                                .class("text-end")
                                                                .child(html!("span", {
                                                                    .class("fw-bold")
                                                                    .apply(|dom| if matches!(cmp, LabCmp::Normal) {
                                                                        dom.class("text-primary")
                                                                    } else {
                                                                        dom.class("text-danger")
                                                                    })
                                                                    .text(&lab.lab_order_result.clone().unwrap_or(String::from("-")))
                                                                }))
                                                                .apply_if(matches!(cmp, LabCmp::High), |dom| { dom
                                                                    .child(html!("span", {
                                                                        .class(class::BOLD_RED)
                                                                        .text(" H")
                                                                    }))
                                                                })
                                                                .apply_if(matches!(cmp, LabCmp::Low), |dom| { dom
                                                                    .child(html!("span", {
                                                                        .class(class::BOLD_RED)
                                                                        .text(" L")
                                                                    }))
                                                                })
                                                                .apply(|dom| {
                                                                    if lab.lab_order_result.is_some() && lab.lab_name.as_str() != "CrCl" { dom
                                                                        .style("cursor","pointer")
                                                                        .event(clone!(app, page, lab, visit => move |_:events::Click| {
                                                                            if let (Some(hn), Some(lab_items_code)) = (&visit.hn, opt_zero_none(lab.lab_items_code)) {
                                                                                let lab_history_modal = LabHistory::new(
                                                                                    Mutable::new(hn.to_owned()),
                                                                                    lab_items_code,
                                                                                    &lab.lab_items_name_ref,
                                                                                    &lab.lab_items_unit,
                                                                                    &lab.lab_order_number,
                                                                                );
                                                                                page.lab_history_modal.set(Some(lab_history_modal));
                                                                                app.show_modal_backdrop();
                                                                            }
                                                                        }))
                                                                    } else {
                                                                        dom.style("cursor","default")
                                                                    }
                                                                })
                                                            }),
                                                        ]
                                                    }))
                                                })
                                            }))
                                        }),
                                    ])
                                }))
                            }))
                        }
                    })))
                    .child_signal(page.lab_history_modal.signal_cloned().map(clone!(app, page => move |opt| {
                        opt.map(|modal| {
                            LabHistory::render_modal(modal, page.lab_history_modal.clone(), None, app.clone())
                        })
                    })))
                }),
            ])
        })
    }

    pub fn render_visit_message(visit: &Rc<PrescriptionVn>, app: Rc<App>) -> Dom {
        let messages = visit.drug_alert_messages(app.state());
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {.class(class::BOLD_T2).text("ข้อความเตือนการใช้ยา")}),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    .apply(|dom| {
                        if messages.is_empty() {
                            dom.text("ไม่มีข้อความเตือนการใช้ยา")
                        } else {
                            dom.class(class::TXT_WHITE_RED_ROUND_PB)
                        }
                    })
                    .children(messages.iter().map(|msg| {
                        html!("li", {.text(msg)})
                    }))
                }),
            ])
        })
    }

    pub fn render_visit_action(visit: &Rc<PrescriptionVn>, allow_patch: bool, page: Rc<Self>, app: Rc<App>) -> Dom {
        let total_minutes_opt = if let (Some(visit_datetime), Some(pharmacist_done_time)) = (datetime_from_opt(visit.vstdate, visit.vsttime), visit.pharmacist_done_time) {
            Some((pharmacist_done_time - visit_datetime).whole_minutes())
        } else {
            None
        };

        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .class(class::BOLD_T2)
                    .text("บันทึกเวลาดำเนินการ")
                    .apply(|dom| {
                        if let Some(total_minutes) = total_minutes_opt {
                            dom.text(" (")
                            .text(&total_minutes.to_string())
                            .text(" นาที)")
                        } else {
                            dom
                        }
                    })
                }),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    // ACCEPT
                    .apply(|dom| {
                        if visit.vn.is_some() && app.endpoint_is_allow(&Method::POST, &EndPoint::PrescrptionScreen, false) {
                            let edit_btn_opt = if visit.pharmacist_check_time.is_none() {
                                Some(html!("button" => HtmlButtonElement, {
                                    .attr("type", "button")
                                    .apply(|d| {
                                        if visit.pharmacist_accept_time.is_some() {
                                            d.class(class::BTN_R_REDO)
                                        } else {
                                            d.class(class::BTN_R_BLUE)
                                        }
                                    })
                                    .text("รับรายการ")
                                    .apply(mixins::click_with_loader_checked(clone!(app, page, visit => move || {
                                        Self::insert_pharmacist_accept(visit.clone(), page.clone(), app.clone());
                                    }), app.state()))
                                }))
                            } else {
                                None
                            };
                            if let (Some(pharmacist_accept_name), Some(pharmacist_accept_time)) = (&visit.pharmacist_accept_name, visit.pharmacist_accept_time) {
                                let diff_minutes_opt = if let Some(visit_datetime) = datetime_from_opt(visit.vstdate, visit.vsttime) {
                                    Some((pharmacist_accept_time - visit_datetime).whole_minutes())
                                } else {
                                    None
                                };
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .child(html!("span", {
                                        .child(html!("b", {.text("รับรายการ : ")}))
                                        .text(&datetime_th_relative(&pharmacist_accept_time))
                                        .apply(|d| {
                                            if let Some(diff_minutes) = diff_minutes_opt {
                                                d.text(" (")
                                                .text(&diff_minutes.to_string())
                                                .text(" นาที)")
                                            } else {
                                                d
                                            }
                                        })
                                        .child(html!("br"))
                                        .text("โดย ")
                                        .text(pharmacist_accept_name)
                                    }))
                                    .apply(|d| {
                                        if let Some(edit_btn) = edit_btn_opt {
                                            d.child(edit_btn)
                                        } else {
                                            d
                                        }
                                    })
                                }))
                            } else {
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .apply(|d| {
                                        if let Some(edit_btn) = edit_btn_opt {
                                            d.child(edit_btn)
                                        } else {
                                            d
                                        }
                                    })
                                }))
                            }
                        } else {
                            dom
                        }
                    })
                    // CHECK
                    .apply(|dom| {
                        if allow_patch && visit.vn.is_some() && visit.pharmacist_accept_time.is_some() {
                            let edit_btn_opt = if visit.pharmacist_done_time.is_none() {
                                Some(html!("button" => HtmlButtonElement, {
                                    .attr("type", "button")
                                    .apply(|d| {
                                        if visit.pharmacist_check_time.is_some() {
                                            d.class(class::BTN_R_REDO)
                                        } else {
                                            d.class(class::BTN_R_BLUE)
                                        }
                                    })
                                    .text("ตรวจสอบ")
                                    .apply(mixins::click_with_loader_checked(clone!(app, page, visit => move || {
                                        Self::update_pharmacist_check(visit.clone(), page.clone(), app.clone());
                                    }), app.state()))
                                }))
                            } else {
                                None
                            };
                            if let (Some(pharmacist_check_name), Some(pharmacist_check_time)) = (&visit.pharmacist_check_name, visit.pharmacist_check_time) {
                                let diff_minutes_opt = if let Some(pharmacist_accept_time) = visit.pharmacist_accept_time {
                                    Some((pharmacist_check_time - pharmacist_accept_time).whole_minutes())
                                } else {
                                    None
                                };
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .child(html!("span", {
                                        .child(html!("b", {.text("ตรวจสอบ : ")}))
                                        .text(&datetime_th_relative(&pharmacist_check_time))
                                        .apply(|d| {
                                            if let Some(diff_minutes) = diff_minutes_opt {
                                                d.text(" (")
                                                .text(&diff_minutes.to_string())
                                                .text(" นาที)")
                                            } else {
                                                d
                                            }
                                        })
                                        .child(html!("br"))
                                        .text("โดย ")
                                        .text(pharmacist_check_name)
                                    }))
                                    .apply(|d| {
                                        if let Some(edit_btn) = edit_btn_opt {
                                            d.child(edit_btn)
                                        } else {
                                            d
                                        }
                                    })
                                }))
                            } else {
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .apply(|d| {
                                        if let Some(edit_btn) = edit_btn_opt {
                                            d.child(edit_btn)
                                        } else {
                                            d
                                        }
                                    })
                                }))
                            }
                        } else {
                            dom
                        }
                    })
                    // DONE
                    .apply(|dom| {
                        if allow_patch && visit.vn.is_some() && visit.pharmacist_accept_time.is_some() && visit.pharmacist_check_time.is_some(){
                            let edit_btn = html!("button" => HtmlButtonElement, {
                                .attr("type", "button")
                                .apply(|d| {
                                        if visit.pharmacist_done_time.is_some() {
                                            d.class(class::BTN_R_REDO)
                                        } else {
                                            d.class(class::BTN_R_BLUE)
                                        }
                                    })
                                .text("จ่ายยา")
                                .apply(mixins::click_with_loader_checked(clone!(app, page, visit => move || {
                                    Self::update_pharmacist_done(visit.clone(), page.clone(), app.clone());
                                }), app.state()))
                            });
                            if let (Some(pharmacist_done_name), Some(pharmacist_done_time)) = (&visit.pharmacist_done_name, visit.pharmacist_done_time) {
                                let diff_minutes_opt = if let Some(pharmacist_check_time) = visit.pharmacist_check_time {
                                    Some((pharmacist_done_time - pharmacist_check_time).whole_minutes())
                                } else {
                                    None
                                };
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .children([
                                        html!("span", {
                                            .child(html!("b", {.text("จ่ายยา : ")}))
                                            .text(&datetime_th_relative(&pharmacist_done_time))
                                            .apply(|d| {
                                                if let Some(diff_minutes) = diff_minutes_opt {
                                                    d.text(" (")
                                                    .text(&diff_minutes.to_string())
                                                    .text(" นาที)")
                                                } else {
                                                    d
                                                }
                                            })
                                            .child(html!("br"))
                                            .text("โดย ")
                                            .text(pharmacist_done_name)
                                        }),
                                        edit_btn,
                                    ])
                                }))
                            } else {
                                dom.child(html!("li", {
                                    .class("mb-1")
                                    .child(edit_btn)
                                }))
                            }
                        } else {
                            dom
                        }
                    })
                }),
            ])
        })
    }

    pub fn render_visit_postal(visit: &Rc<PrescriptionVn>, allow_patch: bool, page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .class(class::BOLD_T2)
                    .text("บันทึกการส่งยาทางไปรษณีย์")
                }),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    .apply(|dom| {
                        if visit.vn.is_some() && visit.pharmacist_check_time.is_some() {
                            let is_ok = visit.postal_status.as_ref().map(|s| s == "Y");
                            let edit_btn_opt = allow_patch.then(|| {
                                html!("button" => HtmlButtonElement, {
                                    .attr("type", "button")
                                    .apply(|d| {
                                        match is_ok {
                                            Some(true) => {
                                                d.class(class::BTN_R_REDO)
                                                .text("ยกเลิก")
                                            }
                                            Some(false) => {
                                                d.class(class::BTN_R_REDO)
                                                .text("ส่งใหม่")
                                            }
                                            None => {
                                                d.class(class::BTN_R_BLUE)
                                                .text("ส่งยาทางไปรษณีย์")
                                            }
                                        }
                                    })
                                    .apply(mixins::click_with_loader_checked(clone!(app, page, visit => move || {
                                        Self::update_postal(!is_ok.unwrap_or_default(), visit.clone(), page.clone(), app.clone());
                                    }), app.state()))
                                })
                            });
                            if let (Some(postal_doctor_name), Some(postal_time)) = (&visit.postal_doctor_name, visit.postal_time) {
                                dom.children([
                                    html!("li", {
                                        .class("mb-1")
                                        .child(html!("span", {
                                            .child(html!("b", {.text(if is_ok.unwrap_or_default() {"จัดส่ง : "} else {"ยกเลิกการส่ง : "})}))
                                            .text(&datetime_th_relative(&postal_time))
                                            .text(" โดย ")
                                            .text(postal_doctor_name)
                                        }))
                                    }),
                                    html!("div", {
                                        .class("text-end")
                                        .apply(|d| {
                                            if let Some(edit_btn) = edit_btn_opt {
                                                d.child(edit_btn)
                                            } else {
                                                d
                                            }
                                        })
                                    }),
                                ])
                            } else {
                                dom.child(html!("div", {
                                    .class("text-end")
                                    .apply(|d| {
                                        if let Some(edit_btn) = edit_btn_opt {
                                            d.child(edit_btn)
                                        } else {
                                            d
                                        }
                                    })
                                }))
                            }
                        } else {
                            dom.child(html!("div", {
                                .text("รอรับรายการ")
                            }))
                        }
                    })
                }),
            ])
        })
    }

    pub fn render_visit_telemed(visit: &Rc<PrescriptionVn>, allow_patch: bool, page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .class(class::BOLD_T2)
                    .text("บันทึกการให้บริการ Telemed")
                }),
                html!("ul", {
                    .class(class::BORDER_T2_Y)
                    .apply(|dom| {
                        if visit.vn.is_some() {
                            dom.children([
                                html!("li", {
                                    .class(class::ROW)
                                    .children([
                                        html!("label", {
                                            .class(class::COL_SM3_R)
                                            .attr("for","telemed_add")
                                            .text("ยาใหม่")
                                        }),
                                        html!("div", {
                                            .class("col-sm-9")
                                            .child(html!("textarea" => HtmlTextAreaElement, {
                                                .class(class::FORM_CTRL_SM)
                                                .attr("id","telemed_add")
                                                .attr("rows","1")
                                                .apply_if(!allow_patch, |d| d.attr("disabled",""))
                                                .apply(mixins::textarea_value_auto_expand(page.telemed_add.clone(), page.telemed_changed.clone()))
                                            }))
                                        }),
                                    ])
                                }),
                                html!("li", {
                                    .class(class::ROW)
                                    .children([
                                        html!("label", {
                                            .class(class::COL_SM3_R)
                                            .attr("for","telemed_dose_up")
                                            .text("เพิ่มขนาดยา")
                                        }),
                                        html!("div", {
                                            .class("col-sm-9")
                                            .child(html!("textarea" => HtmlTextAreaElement, {
                                                .class(class::FORM_CTRL_SM)
                                                .attr("id","telemed_dose_up")
                                                .attr("rows","1")
                                                .apply_if(!allow_patch, |d| d.attr("disabled",""))
                                                .apply(mixins::textarea_value_auto_expand(page.telemed_dose_up.clone(), page.telemed_changed.clone()))
                                            }))
                                        }),
                                    ])
                                }),
                                html!("li", {
                                    .class(class::ROW)
                                    .children([
                                        html!("label", {
                                            .class(class::COL_SM3_R)
                                            .attr("for","telemed_dose_down")
                                            .text("ลดขนาดยา")
                                        }),
                                        html!("div", {
                                            .class("col-sm-9")
                                            .child(html!("textarea" => HtmlTextAreaElement, {
                                                .class(class::FORM_CTRL_SM)
                                                .attr("id","telemed_dose_down")
                                                .attr("rows","1")
                                                .apply_if(!allow_patch, |d| d.attr("disabled",""))
                                                .apply(mixins::textarea_value_auto_expand(page.telemed_dose_down.clone(), page.telemed_changed.clone()))
                                            }))
                                        }),
                                    ])
                                }),
                                html!("li", {
                                    .class(class::ROW)
                                    .children([
                                        html!("label", {
                                            .class(class::COL_SM3_R)
                                            .attr("for","telemed_off")
                                            .text("หยุดยา")
                                        }),
                                        html!("div", {
                                            .class("col-sm-9")
                                            .child(html!("textarea" => HtmlTextAreaElement, {
                                                .class(class::FORM_CTRL_SM)
                                                .attr("id","telemed_off")
                                                .attr("rows","1")
                                                .apply_if(!allow_patch, |d| d.attr("disabled",""))
                                                .apply(mixins::textarea_value_auto_expand(page.telemed_off.clone(), page.telemed_changed.clone()))
                                            }))
                                        }),
                                    ])
                                }),
                                html!("li", {
                                    .class(class::ROW)
                                    .children([
                                        html!("label", {
                                            .class(class::COL_SM3_R)
                                            .attr("for","telemed_other")
                                            .text("อื่นๆ")
                                        }),
                                        html!("div", {
                                            .class("col-sm-9")
                                            .child(html!("textarea" => HtmlTextAreaElement, {
                                                .class(class::FORM_CTRL_SM)
                                                .attr("id","telemed_other")
                                                .attr("rows","1")
                                                .apply_if(!allow_patch, |d| d.attr("disabled",""))
                                                .apply(mixins::textarea_value_auto_expand(page.telemed_other.clone(), page.telemed_changed.clone()))
                                            }))
                                        }),
                                    ])
                                }),
                            ])
                            .apply(|dom| {
                                let edit_btn_opt = allow_patch.then(|| {
                                    html!("button" => HtmlButtonElement, {
                                        .attr("type", "button")
                                        .class(class::BTN_R_BLUE)
                                        .text("บันทึก")
                                        .apply(mixins::click_with_loader_checked_or_true_disable_signal(clone!(app, page, visit => move || {
                                            Self::update_telemed(visit.clone(), page.clone(), app.clone());
                                        }), not(page.telemed_changed.signal()), app.state()))
                                    })
                                });
                                if let (Some(telemed_doctor_name), Some(telemed_time)) = (&visit.telemed_doctor_name, visit.telemed_time) {
                                    dom.children([
                                        html!("li", {
                                            .class("my-2")
                                            .child(html!("span", {
                                                .child(html!("b", {.text("บันทึก : ")}))
                                                .text(&datetime_th_relative(&telemed_time))
                                                .text(" โดย ")
                                                .text(telemed_doctor_name)
                                            }))
                                        }),
                                        html!("div", {
                                            .class(class::TXT_R_B2)
                                            .apply(|d| {
                                                if let Some(edit_btn) = edit_btn_opt {
                                                    d.child_signal(page.telemed_changed.signal().map(clone!(page, visit => move |telemed_changed| {
                                                        telemed_changed.then(|| {
                                                            html!("button" => HtmlButtonElement, {
                                                                .attr("type", "button")
                                                                .class(class::BTN_R_GRAY)
                                                                .text("ยกเลิก")
                                                                .event(clone!(page, visit => move |_:events::Click| {
                                                                    page.set_telemed(&visit);
                                                                }))
                                                            })
                                                        })
                                                    })))
                                                    .child(edit_btn)
                                                } else {
                                                    d
                                                }
                                            })
                                        }),
                                    ])
                                } else {
                                    dom.child(html!("div", {
                                        .class(class::TXT_R_B2)
                                        .apply(|d| {
                                            if let Some(edit_btn) = edit_btn_opt {
                                                d.child(edit_btn)
                                            } else {
                                                d
                                            }
                                        })
                                    }))
                                }
                            })
                        } else {
                            dom.child(html!("div", {
                                // vn never None
                                .text("ไม่มีข้อมูล")
                            }))
                        }
                    })
                }),
            ])
        })
    }

    pub fn render_pharmacy_care(visit: &Rc<PrescriptionVn>, allow_patch: bool, page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::BOX_ROUND_T)
            .style("break-inside","avoid")
            .children([
                html!("div", {
                    .class(class::BOLD_T2)
                    .text("Pharmacy Care")
                }),
                html!("div", {
                    .class("col")
                    .child(html!("textarea" => HtmlTextAreaElement, {
                        .class(class::FORM_CTRL_SM)
                        .attr("rows","1")
                        .apply_if(!allow_patch, |d| d.attr("disabled",""))
                        .attr("name","pharmacy_care")
                        .apply(mixins::textarea_value_auto_expand(page.pharmacy_care.clone(), page.pharmacy_care_changed.clone()))
                    }))
                }),
            ])
            .apply(|dom| {
                let edit_btn_opt = allow_patch.then(|| {
                    html!("button" => HtmlButtonElement, {
                        .attr("type", "button")
                        .class(class::BTN_R_BLUE)
                        .text("บันทึก")
                        .apply(mixins::click_with_loader_checked_or_true_disable_signal(clone!(app, page, visit => move || {
                            Self::update_pharmacy_care(visit.clone(), page.clone(), app.clone());
                        }), not(page.pharmacy_care_changed.signal()), app.state()))
                    })
                });
                if let (Some(pharmacy_care_doctor_name), Some(pharmacy_care_time)) = (&visit.pharmacy_care_doctor_name, visit.pharmacy_care_time) {
                    dom.children([
                        html!("ul", {
                            .child(html!("li", {
                                .class("my-2")
                                .child(html!("span", {
                                    .child(html!("b", {.text("บันทึก : ")}))
                                    .text(&datetime_th_relative(&pharmacy_care_time))
                                    .text(" โดย ")
                                    .text(pharmacy_care_doctor_name)
                                }))
                            }))
                        }),
                        html!("div", {
                            .class(class::TXT_R_B2)
                            .apply(|d| {
                                if let Some(edit_btn) = edit_btn_opt {
                                    d.child_signal(page.pharmacy_care_changed.signal().map(clone!(page, visit => move |pharmacy_care_changed| {
                                        pharmacy_care_changed.then(|| {
                                            html!("button" => HtmlButtonElement, {
                                                .attr("type", "button")
                                                .class(class::BTN_R_GRAY)
                                                .text("ยกเลิก")
                                                .event(clone!(page, visit => move |_:events::Click| {
                                                    page.pharmacy_care.set(visit.pharmacy_care.clone().unwrap_or_default());
                                                    page.pharmacy_care_changed.set_neq(false);
                                                }))
                                            })
                                        })
                                    })))
                                    .child(edit_btn)
                                } else {
                                    d
                                }
                            })
                        }),
                    ])
                } else {
                    dom.child(html!("div", {
                        .class(class::TXT_R_B2)
                        .apply(|d| {
                            if let Some(edit_btn) = edit_btn_opt {
                                d.child(edit_btn)
                            } else {
                                d
                            }
                        })
                    }))
                }
            })
        })
    }

    pub fn render_modal(page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .child(Self::render_modal_dialog(page.clone(), app.clone()))
            .apply(modal_show_bool_mixins(page.show_last_drug_modal.clone(), app))
        })
    }

    fn render_modal_dialog(page: Rc<Self>, app: Rc<App>) -> Dom {
        html!("div", {
            .class(class::MODAL_DIALOG_FULL_C)
            .child(html!("div", {
                .class(class::MODAL_CONTENT_X)
                .children([
                    html!("div", {
                        .class("modal-header")
                        .children([
                            html!("h5", {
                                .class("modal-title")
                                .text("รายการยา")
                                .text_signal(page.visit.signal_ref(|opt| opt.as_ref().and_then(|visit| visit.vn.clone()).map(|vn| [" VN: ", &vn].concat()).unwrap_or_default()))
                                .text_signal(page.visit.signal_ref(|opt| opt.as_ref().and_then(|visit| visit.an.clone()).map(|an| [" AN: ", &an].concat()).unwrap_or_default()))
                            }),
                            html!("button", {
                                .attr("type", "button")
                                .class("btn-close")
                                .attr("aria-label", "Close")
                                .event(clone!(app, page => move |_: events::Click| {
                                    app.clear_modal_backdrop();
                                    page.show_last_drug_modal.set(false);
                                }))
                            }),
                        ])
                    }),
                    html!("div", {
                        .class("modal-body")
                        .child(html!("div", {
                            .class("col-12")
                            .children([
                                html!("div", {
                                    .class("overflow-auto")
                                    .style("overflow-y","auto")
                                    .children([
                                        html!("div", {
                                            .class(class::BOLD_T2)
                                            .text("รายการยาปัจจุบัน")
                                            .child_signal(page.is_med_unique.signal().map(|is_unique| {
                                                (!is_unique).then(|| {
                                                    html!("span", {.class("text-danger").text(" (พบรายการยาที่มี generic name ซ้ำกัน)")})
                                                })
                                            }))
                                        }),
                                        html!("table", {
                                            .class(class::TABLE_SM_STRIP)
                                            .children([
                                                html!("thead", {
                                                    .child(html!("tr", {
                                                        .children([
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("#")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("ยาปัจจุบัน")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("ยาเดิม")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("วิธีใช้ปัจจุบัน")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("วิธีใช้เดิม")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("จำนวน")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("จำนวนเดิม")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("วันที่ได้รับครั้งก่อนหน้า")}),
                                                            html!("th", {.class("text-nowrap").attr("scope", "col").text("สรุป")}),
                                                        ])
                                                    }))
                                                }),
                                                html!("tbody", {
                                                    .children_signal_vec(page.current_meds.signal_vec_cloned().enumerate().map(clone!(page => move |(i, (med, prevs))| {
                                                        let last_opt = prevs.first().cloned();
                                                        let med_shortlist = med.shortlist();
                                                        let (is_new, is_icode_changed, is_qty_changed, is_strength_changed, is_shortlist_changed) = if let Some(last) = last_opt.as_ref() {
                                                            (false, last.icode != med.icode, last.qty != med.qty, last.strength != med.strength, last.shortlist() != med_shortlist)
                                                        } else {
                                                            (true, false, false, false, false)
                                                        };

                                                        html!("tr", {
                                                            .apply(|dom| {
                                                                if is_new {
                                                                    dom.class("table-info")
                                                                } else if is_icode_changed || is_strength_changed || is_shortlist_changed {
                                                                    dom.class("table-warning")
                                                                } else {
                                                                    dom
                                                                }
                                                            })
                                                            .children([
                                                                html!("td", {.text(&(i.get().unwrap_or_default() + 1).to_string())}),
                                                                html!("td", {.child(html!("span",{.text(&med.med_name())}))}),
                                                                html!("td", {
                                                                    .apply(|dom| {
                                                                        if is_new {
                                                                            dom.text("-")
                                                                        } else if is_icode_changed {
                                                                            dom.class(class::BOLD_RED).text(&last_opt.as_ref().map(|last| last.med_name()).unwrap_or(String::from("ไม่ระบุ")))
                                                                        } else {
                                                                            dom.child(html!("i", {.class(class::FA_CHECK_CIRCLE_GREEN)}))
                                                                        }
                                                                    })
                                                                }),
                                                                html!("td", {.text(&sanity_dot_space(&med_shortlist))}),
                                                                html!("td", {
                                                                    .apply(|dom| {
                                                                        if is_new {
                                                                            dom.text("-")
                                                                        } else if is_shortlist_changed {
                                                                            dom.class(class::BOLD_RED).text(&last_opt.as_ref().map(|last| sanity_dot_space(&last.shortlist())).unwrap_or(String::from("ไม่ระบุ")))
                                                                        } else {
                                                                            dom.child(html!("i", {.class(class::FA_CHECK_CIRCLE_GREEN)}))
                                                                        }
                                                                    })
                                                                }),
                                                                html!("td", {.text(&med.qty.map(|i| i.to_string()).unwrap_or_default())}),
                                                                html!("td", {
                                                                    .apply(|dom| {
                                                                        if is_new {
                                                                            dom.text("-")
                                                                        } else if is_qty_changed {
                                                                            dom.class(class::BOLD_RED).text(&last_opt.as_ref().and_then(|last| last.qty.map(|i| i.to_string())).unwrap_or(String::from("ไม่ระบุ")))
                                                                        } else {
                                                                            dom.child(html!("i", {.class(class::FA_CHECK_CIRCLE_GREEN)}))
                                                                        }
                                                                    })
                                                                }),
                                                                html!("td", {
                                                                    .apply(|dom| {
                                                                        if let Some(last) = last_opt.as_ref() {
                                                                            let rxdate = last.rxdate;
                                                                            dom.text(&date_and_time_th_opt_relative(&rxdate, &last.rxtime))
                                                                            .text_signal(page.visit.signal_ref(move |opt| opt.as_ref().map(|visit| {
                                                                                if let (Some(vst), Some(rx)) = (visit.vstdate, rxdate) {
                                                                                    let diff = (vst - rx).whole_days();
                                                                                        if diff == 0 {
                                                                                            String::from(" (วันเดียวกัน)")
                                                                                        } else {
                                                                                            [" (", &diff.to_string(), " วันก่อน)"].concat()
                                                                                        }
                                                                                } else {
                                                                                    String::new()
                                                                                }
                                                                            }).unwrap_or_default()))
                                                                            .apply_if(last.an.is_some(), |d| d.child(html!("span", {.class(class::BADGE_BLUE_R).style("cursor","default").text("HM")})))
                                                                        } else {
                                                                            dom.text("-")
                                                                        }
                                                                    })
                                                                }),
                                                                html!("td", {
                                                                    .apply(|dom| {
                                                                        if is_new {
                                                                            dom.child(html!("span", {.class(class::BADGE_CYAN_L).style("cursor","default").text("ยาใหม่")}))
                                                                        } else {
                                                                            dom.children([
                                                                                html!("span", {
                                                                                    .class(class::BADGE_L)
                                                                                    .style("cursor","default")
                                                                                    .class(if is_icode_changed {"text-bg-warning"} else {"text-bg-secondary"})
                                                                                    .text(if is_icode_changed {"icode เปลี่ยน"} else {"icode เดิม"})
                                                                                }),
                                                                                html!("span", {
                                                                                    .class(class::BADGE_L)
                                                                                    .style("cursor","default")
                                                                                    .class(if is_qty_changed {"text-bg-warning"} else {"text-bg-secondary"})
                                                                                    .text(if is_qty_changed {"ปริมาณเปลี่ยน"} else {"ปริมาณเดิม"})
                                                                                }),
                                                                                html!("span", {
                                                                                    .class(class::BADGE_L)
                                                                                    .style("cursor","default")
                                                                                    .class(if is_strength_changed {"text-bg-warning"} else {"text-bg-secondary"})
                                                                                    .text(if is_strength_changed {"Strength เปลี่ยน"} else {"Strength เดิม"})
                                                                                }),
                                                                                html!("span", {
                                                                                    .class(class::BADGE_L)
                                                                                    .style("cursor","default")
                                                                                    .class(if is_shortlist_changed {"text-bg-warning"} else {"text-bg-secondary"})
                                                                                    .text(if is_shortlist_changed {"วิธีใช้เปลี่ยน"} else {"วิธีใช้เดิม"})
                                                                                }),
                                                                            ])
                                                                        }
                                                                    })
                                                                    .apply_if(!prevs.is_empty(), |dom| dom
                                                                        .child(html!("span", {
                                                                            .class(class::BADGE_GRAY_L)
                                                                            .style("cursor","pointer")
                                                                            .text("+")
                                                                            .text(&prevs.len().to_string())
                                                                            .child(html!("i", {.class(class::FA_INFO).class("ms-1")}))
                                                                            .attr("title", &prevs.iter().map(|prev| prev.title()).collect::<Vec<String>>().join("\n"))
                                                                        }))
                                                                    )
                                                                })
                                                            ])
                                                        })
                                                    })))
                                                }),
                                            ])
                                        }),
                                    ])
                                    .child_signal(page.previous_meds.signal_vec_cloned().is_empty().map(|is_empty| {
                                        (!is_empty).then(|| {
                                            html!("div", {
                                                .class(class::BOLD_T2)
                                                .text("รายการยาอื่นๆ ที่เคยได้รับในช่วง 6 เดือนก่อน")
                                            })
                                        })
                                    }))
                                    .child_signal(page.previous_meds.signal_vec_cloned().is_empty().map(clone!(page => move |is_empty| {
                                        (!is_empty).then(|| {
                                            html!("table", {
                                                .class(class::TABLE_SM_STRIP)
                                                .children([
                                                    html!("thead", {
                                                        .child(html!("tr", {
                                                            .children([
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("#")}),
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("ยาที่เคยได้รับ")}),
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("วิธีใช้")}),
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("จำนวน")}),
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("วันที่ได้รับยาล่าสุด")}),
                                                                html!("th", {.class("text-nowrap").attr("scope", "col").text("หมายเหตุ")}),
                                                            ])
                                                        }))
                                                    }),
                                                    html!("tbody", {
                                                        .children_signal_vec(page.previous_meds.signal_vec_cloned().enumerate().map(clone!(page => move |(i, (med, prevs))| {
                                                            html!("tr", {
                                                                .children([
                                                                    html!("td", {.text(&(i.get().unwrap_or_default() + 1).to_string())}),
                                                                    html!("td", {.child(html!("span",{.text(&med.med_name())}))}),
                                                                    html!("td", {.text(&sanity_dot_space(&med.shortlist()))}),
                                                                    html!("td", {.text(&med.qty.map(|i| i.to_string()).unwrap_or_default())}),
                                                                    html!("td", {
                                                                        .text(&date_and_time_th_opt_relative(&med.rxdate, &med.rxtime))
                                                                        .text_signal(page.visit.signal_ref(move |opt| opt.as_ref().map(|visit| {
                                                                            if let (Some(vst), Some(rx)) = (visit.vstdate, med.rxdate) {
                                                                                let diff = (vst - rx).whole_days();
                                                                                if diff == 0 {
                                                                                    String::from(" (วันเดียวกัน)")
                                                                                } else {
                                                                                    [" (", &diff.to_string(), " วันก่อน)"].concat()
                                                                                }
                                                                            } else {
                                                                                String::new()
                                                                            }
                                                                        }).unwrap_or_default()))
                                                                        .apply_if(med.an.is_some(), |dom| dom.child(html!("span", {.class(class::BADGE_BLUE_R).style("cursor","default").text("HM")})))
                                                                    }),
                                                                    html!("td", {
                                                                        .apply_if(!prevs.is_empty(), |dom| dom
                                                                            .child(html!("span", {
                                                                                .class(class::BADGE_GRAY_L)
                                                                                .style("cursor","pointer")
                                                                                .text("+")
                                                                                .text(&prevs.len().to_string())
                                                                                .child(html!("i", {.class(class::FA_INFO).class("ms-1")}))
                                                                                .attr("title", &prevs.iter().map(|prev| prev.title()).collect::<Vec<String>>().join("\n"))
                                                                            }))
                                                                        )
                                                                    })
                                                                ])
                                                            })
                                                        })))
                                                    }),
                                                ])
                                            })
                                        })
                                    })))
                                }),
                            ])
                        }))
                    }),
                    html!("div", {
                        .class("modal-footer")
                        .child(html!("button", {
                            .attr("type", "button")
                            .class(class::BTN_GRAY)
                            .child(html!("i", {.class(class::FA_X)}))
                            .text(" ปิด")
                            .event(move |_: events::Click| {
                                app.clear_modal_backdrop();
                                page.show_last_drug_modal.set(false);
                            })
                        }))
                    }),
                ])
            }))
        })
    }
}
