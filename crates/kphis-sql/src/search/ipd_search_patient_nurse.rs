use kphis_model::{score::CONCAT_SQL, search::ipd_search_patient_nurse::IpdSearchPatientNurseRequest};

#[derive(Debug, Default)]
pub struct FilterNurse {
    pub has_patient: bool,
    pub pt_is_num: bool,
    pub anlen_eq_hnlen: bool,
    pub has_ward: bool,
    pub has_doctor: bool,
    pub has_passcode: bool,
}

impl super::FilterPatient for FilterNurse {
    fn has_patient(self) -> Self {
        Self { has_patient: true, ..self }
    }
    fn pt_is_num(self) -> Self {
        Self { pt_is_num: true, ..self }
    }
    fn anlen_eq_hnlen(self) -> Self {
        Self { anlen_eq_hnlen: true, ..self }
    }
}

impl super::FilterWard for FilterNurse {
    fn has_ward(self) -> Self {
        Self { has_ward: true, ..self }
    }
}

impl super::FilterDoctor for FilterNurse {
    fn has_doctor(self) -> Self {
        Self { has_doctor: true, ..self }
    }
}

impl super::FilterPasscode for FilterNurse {
    fn has_passcode(self) -> Self {
        Self { has_passcode: true, ..self }
    }
}

pub fn sql_and_filter(params: IpdSearchPatientNurseRequest, hlen: usize, alen: usize, hosxp: &str, kphis: &str, kphis_extra: &str) -> (String, FilterNurse) {
    let not_empty = params.not_empty();
    let has_patient = not_empty.patient.is_some();
    let select = select(hosxp, kphis, kphis_extra);

    let (where_patient, filter) = match not_empty.patient.as_ref().and_then(|s| urlencoding::decode(s).ok()) {
        Some(patient) => super::where_and_filter_patient(&patient, hlen, alen),
        None => {
            let where_no_pt = super::where_no_patient().to_owned();
            let filter = FilterNurse::default();
            let (where_no_pt, filter) = super::where_and_filter_ward(&not_empty.wards, &where_no_pt, filter);
            super::where_and_filter_doctor(&not_empty.doctor_in_charge, kphis, &where_no_pt, filter)
        }
    };
    let (where_passcode, filter) = super::where_and_filter_passcode(&not_empty.passcode, kphis, &where_patient, filter);
    let where_with_order = super::group_by_patient(has_patient, &where_passcode);

    ([select, where_with_order].concat(), filter)
}

// // ipd-nurse-search-patient-table.php
// SELECT ipt.hn,ipt.an,SUBSTRING(CONCAT(spclty.name,' - ',w.name),1,200) AS sname,w.name AS ward_name,iptadm.bedno,
//     ipt.regdate,ipt.regtime,CONCAT(ipt.regdate,' ',ipt.regtime) AS regdatetime,
//     CONCAT(patient.pname,patient.fname,' ',patient.lname) AS fullname,aa.income AS income,ptt.pcode AS rtcode,ptt.name AS rtname,
//     dt.name AS admdoctor_name,aa.admdate,aa.age_y,aa.age_m,aa.age_d,dc1.name AS dchtype_name,dc2.name AS dchstts_name,di.name AS incharge_doctor_name,
//     GROUP_CONCAT(d3.name ORDER BY status DESC, doctor_in_charge_id ASC SEPARATOR ', ') AS kphis_incharge_doctor_name,
// --  (SELECT CONCAT(vs.vs_datetime,',',kphis.score_total(kphis.score_bt(aa.age_y,vs.bt),kphis.score_pr(aa.age_y,vs.pr),
// --          kphis.score_rr(aa.age_y,vs.rr,vs.respirator),kphis.score_sbp(aa.age_y,vs.sbp,vs.inotrope),
// --          kphis.score_conscious_id(aa.age_y,vs.conscious_id),kphis.score_urine(aa.age_y,vs.urine_amount,vs.urine_duration)))
// --      FROM kphis.ipd_vs_vital_sign vs
// --      WHERE vs.an=ipt.an AND ((vs.bt IS NOT NULL AND TRIM(vs.bt) <> '')
// --          OR (vs.pr IS NOT NULL AND TRIM(vs.pr) <> '')
// --          OR ((vs.rr IS NOT NULL AND TRIM(vs.rr) <> '') AND (vs.respirator IS NOT NULL AND TRIM(vs.respirator) <> ''))
// --          OR ((vs.sbp IS NOT NULL AND TRIM(vs.sbp) <> '') AND (vs.inotrope IS NOT NULL AND TRIM(vs.inotrope) <> ''))
// --          OR (vs.conscious_id IS NOT NULL AND TRIM(vs.conscious_id) <> '')
// --          OR ((vs.urine_amount IS NOT NULL AND TRIM(vs.urine_amount) <> '') AND (vs.urine_duration IS NOT NULL AND TRIM(vs.urine_duration) <> '')))
// --      ORDER BY vs.vs_datetime DESC LIMIT 1) AS vs_datetime_mews,
//     (SELECT CONCAT(IFNULL(vs_datetime,''),'|',IFNULL(bt,''),'|',IFNULL(pr,''),'|',IFNULL(rr,''),'|',IFNULL(sbp,''),'|',IFNULL(inotrope,''),'|',IFNULL(respirator,''),'|',IFNULL(conscious_id,''),'|',
//         IFNULL(urine_amount,''),'|',IFNULL(urine_duration,''),'|',IFNULL(sat,''),'|',IFNULL(o2_id,''),'|',IFNULL(breathing_id,''),'|',IFNULL(avpu_id,''),'|',IFNULL(gut_feeling_id,''),'|',
//         IFNULL(pops_other_id,''),'|',IFNULL(wbc,''),'|',IFNULL(eye,''),'|',IFNULL(verbal,''),'|',IFNULL(movement,''),'|',IFNULL(crt,''),'|',IFNULL(band,'')) FROM kphis.ipd_vs_vital_sign
//         WHERE an=ipt.an GROUP BY vs_datetime ASC LIMIT 1) AS ews_concat,
// --  (SELECT fcnote_patient_type FROM kphis.ipd_focus_note fcnote WHERE fcnote.an=ipt.an ORDER BY fcnote.fcnote_date DESC,fcnote.fcnote_time DESC LIMIT 1) AS max_fcnote_patient_type,
// --  (SELECT MAX(CONCAT(fcnote_date,' ',fcnote_time)) FROM kphis.ipd_focus_note fcnote WHERE fcnote.an=ipt.an) AS max_fcnote_datetime,
//     (SELECT CONCAT(IFNULL(fcnote_patient_type,''),'|',IFNULL(fcnote_date,''),'|',IFNULL(fcnote_time,''),'|',IFNULL(draft,'')) FROM kphis.ipd_focus_note WHERE an=ipt.an ORDER BY fcnote_date DESC,fcnote_time DESC LIMIT 1) AS max_fcnote_concat,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_focus_note WHERE an=ipt.an AND draft='Y')) AS fcnote_draft_exists,
//     (SELECT MAX(CONCAT(order_date,' ',order_time)) FROM kphis.ipd_order WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y') AS max_order_datetime,
//     IF(wp.ward IS NOT NULL,1,0) AS wp_status,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_dr_admission_note dan WHERE dan.an=ipt.an)) AS dr_admission_note_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_nurse_admission_note nan WHERE nan.an=ipt.an)) AS nurse_admission_note_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_order WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y' AND ipd_order.order_owner_type='doctor' AND ipd_order.nurse_accept_time IS NULL)) AS nurse_not_accept_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_order
//         JOIN kphis.ipd_order_item oi ON ipd_order.order_id=oi.order_id AND oi.order_item_type='discharge'
//         LEFT JOIN kphis.ipd_order_item ooi ON ooi.order_item_id=oi.off_order_item_id
//         WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y' AND ooi.order_item_id IS NULL)) AS discharge_order_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_order
//         JOIN kphis.ipd_order_item ON ipd_order.order_id=ipd_order_item.order_id AND ipd_order_item.stat='Y'
//         WHERE ipd_order.an=ipt.an AND ipd_order.nurse_accept_time IS NULL AND ipd_order.order_confirm='Y' AND ipd_order.order_owner_type='doctor')) AS stat_order_nurse_not_accept_exists,
//     (SELECT
//         EXISTS(SELECT * FROM hos.lab_head WHERE vn=ipt.an AND report_date IS NULL AND confirm_report<>'Y') OR
//         EXISTS(SELECT * FROM hos.lab_head WHERE vn=ipt.vn AND report_date IS NULL AND confirm_report<>'Y')
//     ) AS lab_unreported_exists,
//     (SELECT
//         EXISTS(SELECT * FROM hos.lab_head h LEFT JOIN kphis.ipd_lab_read lr ON lr.lab_order_number=h.lab_order_number WHERE h.vn=ipt.an AND h.confirm_report='Y' AND lr.lab_order_number IS NULL) OR
//         EXISTS(SELECT * FROM hos.lab_head h LEFT JOIN kphis.ipd_lab_read lr ON lr.lab_order_number=h.lab_order_number WHERE h.vn=ipt.vn AND h.confirm_report='Y' AND lr.lab_order_number IS NULL)
//     ) AS lab_unreaded_exists,
//     (SELECT
//         EXISTS(SELECT * FROM hos.xray_report xr LEFT JOIN kphis.ipd_xray_read r ON r.xn=xr.xn WHERE xr.an=ipt.an AND xr.confirm='Y' AND r.xn IS NULL) OR
//         EXISTS(SELECT * FROM hos.xray_report xr LEFT JOIN kphis.ipd_xray_read r ON r.xn=xr.xn WHERE xr.vn=ipt.vn AND xr.confirm='Y' AND r.xn IS NULL)
//     ) AS xray_unreaded_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_med_reconciliation mr WHERE mr.an=ipt.an AND mr.phamacist_confirm_datetime IS NOT NULL AND mr.doctor_confirm_datetime IS NULL)) AS mr_unconfirmed_exists,
//     (SELECT EXISTS(SELECT * FROM kphis.ipd_med_reconciliation mr WHERE mr.an=ipt.an AND mr.phamacist_confirm_datetime IS NOT NULL AND mr.doctor_confirm_datetime IS NOT NULL)) AS mr_confirmed_exists
// FROM hos.ipt
//     LEFT JOIN hos.spclty ON spclty.spclty=ipt.spclty
//     LEFT JOIN hos.iptadm ON iptadm.an=ipt.an
//     LEFT JOIN hos.patient ON patient.hn=ipt.hn
//     LEFT JOIN hos.doctor dt ON dt.code=ipt.admdoctor
//     LEFT JOIN hos.roomno ON roomno.roomno=iptadm.roomno
//     LEFT JOIN hos.an_stat aa ON aa.an=ipt.an
//     LEFT JOIN hos.ward w ON w.ward=ipt.ward
//     LEFT JOIN hos.dchtype dc1 ON dc1.dchtype=ipt.dchtype
//     LEFT JOIN hos.dchstts dc2 ON dc2.dchstts=ipt.dchstts
//     LEFT JOIN hos.doctor di ON di.code=ipt.incharge_doctor
//     LEFT JOIN hos.pttype ptt ON ptt.pttype=ipt.pttype
//     LEFT JOIN kphis.ipd_doctor_in_charge ipd_dr ON ipd_dr.an=ipt.an AND ipd_dr.activated='on'
//     LEFT JOIN hos.doctor d3 ON d3.`code`=ipd_dr.doctor
//     LEFT JOIN kphis.ipd_ward_passcode wp ON wp.ward=ipt.ward
//     LEFT JOIN kphis.opd_er_order_master om ON om.vn=ipt.vn
fn select(hosxp: &str, kphis: &str, kphis_extra: &str) -> String {
    [
        "SELECT ipt.hn,ipt.an,SUBSTRING(CONCAT(spclty.name,' - ',w.name),1,200) AS sname,w.name AS ward_name,iptadm.bedno,\
            ipt.regdate,ipt.regtime,ADDTIME(CONVERT(ipt.regdate,DATETIME),ipt.regtime) AS regdatetime,\
            CONCAT(patient.pname,patient.fname,' ',patient.lname) AS fullname,patient.birthday,aa.income AS income,ptt.pcode AS rtcode,ptt.name AS rtname,sex.`name` AS sex_name,\
            dt.name AS admdoctor_name,aa.admdate,aa.age_y,aa.age_m,aa.age_d,dc1.name AS dchtype_name,dc2.name AS dchstts_name,di.name AS incharge_doctor_name,\
            GROUP_CONCAT(d3.name ORDER BY status DESC, doctor_in_charge_id ASC SEPARATOR ', ') AS kphis_incharge_doctor_name,\
            (SELECT GROUP_CONCAT(CONCAT(doctor_reply.`name`,', ',doctor_reply2.`name`) ORDER BY idc_reply.consult_reply_id ASC SEPARATOR '|') \
                FROM ",kphis,".ipd_dr_consult idc \
                    LEFT JOIN ",kphis,".ipd_dr_consult_signature_reply idc_reply ON idc_reply.consult_id=idc.consult_id \
                    LEFT JOIN ",hosxp,".doctor doctor_reply ON doctor_reply.`code`=idc_reply.consult_doctorcode_reply \
                    LEFT JOIN ",hosxp,".doctor doctor_reply2 ON doctor_reply2.`code`=idc_reply.consult_doctorcode_reply_person2 \
                WHERE idc.an=ipt.an) AS consult_reply_name,\
            (SELECT ",CONCAT_SQL," FROM ",kphis,".ipd_vs_vital_sign WHERE an=ipt.an ORDER BY vs_datetime DESC LIMIT 1) AS ews_concat,\
            (SELECT CONCAT(IFNULL(fcnote_patient_type,''),'|',IFNULL(fcnote_date,''),'|',IFNULL(fcnote_time,''),'|',IFNULL(draft,'')) FROM ",kphis,".ipd_focus_note WHERE an=ipt.an ORDER BY fcnote_date DESC,fcnote_time DESC LIMIT 1) AS max_fcnote_concat,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_focus_note WHERE an=ipt.an AND draft='Y')) AS fcnote_draft_exists,\
            (SELECT MAX(ADDTIME(CONVERT(order_date,DATETIME),order_time)) FROM ",kphis,".ipd_order WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y') AS max_order_datetime,\
            IF(wp.ward IS NOT NULL,1,0) AS wp_status,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_dr_admission_note dan WHERE dan.an=ipt.an)) AS dr_admission_note_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_nurse_admission_note nan WHERE nan.an=ipt.an)) AS nurse_admission_note_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_order WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y' AND ipd_order.order_owner_type='doctor' AND ipd_order.nurse_accept_time IS NULL)) AS nurse_not_accept_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_order \
                JOIN ",kphis,".ipd_order_item oi ON ipd_order.order_id=oi.order_id AND oi.order_item_type='discharge' \
                LEFT JOIN ",kphis,".ipd_order_item ooi ON ooi.order_item_id=oi.off_order_item_id \
                WHERE ipd_order.an=ipt.an AND ipd_order.order_confirm='Y' AND ooi.order_item_id IS NULL)) AS discharge_order_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_order \
                JOIN ",kphis,".ipd_order_item ON ipd_order.order_id=ipd_order_item.order_id AND ipd_order_item.stat='Y' \
                WHERE ipd_order.an=ipt.an AND ipd_order.nurse_accept_time IS NULL AND ipd_order.order_confirm='Y' AND ipd_order.order_owner_type='doctor')) AS stat_order_nurse_not_accept_exists,\
            (SELECT \
                EXISTS(SELECT * FROM ",hosxp,".lab_head WHERE vn=ipt.an AND report_date IS NULL AND confirm_report<>'Y') OR \
                EXISTS(SELECT * FROM ",hosxp,".lab_head WHERE vn=ipt.vn AND report_date IS NULL AND confirm_report<>'Y') \
            ) AS lab_unreported_exists,\
            (SELECT \
                EXISTS(SELECT * FROM ",hosxp,".lab_head h LEFT JOIN ",kphis,".ipd_lab_read lr ON lr.lab_order_number=h.lab_order_number WHERE h.vn=ipt.an AND h.confirm_report='Y' AND lr.lab_order_number IS NULL) OR \
                EXISTS(SELECT * FROM ",hosxp,".lab_head h LEFT JOIN ",kphis,".ipd_lab_read lr ON lr.lab_order_number=h.lab_order_number WHERE h.vn=ipt.vn AND h.confirm_report='Y' AND lr.lab_order_number IS NULL) \
            ) AS lab_unreaded_exists,\
            (SELECT \
                EXISTS(SELECT * FROM ",hosxp,".xray_report xr LEFT JOIN ",kphis,".ipd_xray_read r ON r.xn=xr.xn WHERE xr.an=ipt.an AND xr.confirm='Y' AND r.xn IS NULL) OR \
                EXISTS(SELECT * FROM ",hosxp,".xray_report xr LEFT JOIN ",kphis,".ipd_xray_read r ON r.xn=xr.xn WHERE xr.vn=ipt.vn AND xr.confirm='Y' AND r.xn IS NULL) \
            ) AS xray_unreaded_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_med_reconciliation mr WHERE mr.an=ipt.an AND mr.phamacist_confirm_datetime IS NOT NULL AND mr.doctor_confirm_datetime IS NULL)) AS mr_unconfirmed_exists,\
            (SELECT EXISTS(SELECT * FROM ",kphis,".ipd_med_reconciliation mr WHERE mr.an=ipt.an AND mr.phamacist_confirm_datetime IS NOT NULL AND mr.doctor_confirm_datetime IS NOT NULL)) AS mr_confirmed_exists,\
            (SELECT EXISTS(SELECT ia.action_id,dud.monitor_status,dud.monitor_count,dud.monitor_duration,COUNT(im.monitor_id) AS m_count,TIMESTAMPDIFF(MINUTE,TIMESTAMP(ia.action_date, ia.action_time),MAX(im.monitor_datetime)) AS m_duration,\
                (SELECT monitor_abnormal FROM ",kphis_extra,".ipd_nurse_index_monitor WHERE action_id=ia.action_id AND monitor_abnormal IS NOT NULL AND monitor_datetime IS NOT NULL ORDER BY monitor_datetime DESC LIMIT 1) AS monitor_abnormal \
                FROM ",kphis,".ipd_nurse_index_action ia \
                    LEFT JOIN ",kphis_extra,".ipd_nurse_index_monitor im ON im.action_id=ia.action_id AND im.monitor_abnormal IS NOT NULL AND im.monitor_datetime IS NOT NULL \
                    LEFT JOIN ",kphis,".ipd_nurse_index_plan ip ON ip.plan_id=ia.plan_id \
                    LEFT JOIN ",kphis,".ipd_order_item oi ON oi.order_item_id=ip.order_item_id \
                    LEFT JOIN ",kphis,".kphis_drug_use_duration dud ON dud.icode=oi.icode \
                WHERE ia.an=ipt.an AND ia.action_date IS NOT NULL AND ia.action_time IS NOT NULL \
                GROUP BY ia.action_id \
                HAVING monitor_abnormal='Y' OR (monitor_status='Y' AND ((monitor_count > 0 AND m_count=0) \
                    OR (monitor_abnormal='N' AND (monitor_count > m_count OR monitor_duration > m_duration)))))) AS need_monitor \
        FROM ",hosxp,".ipt \
            LEFT JOIN ",hosxp,".spclty ON spclty.spclty=ipt.spclty \
            LEFT JOIN ",hosxp,".iptadm ON iptadm.an=ipt.an \
            LEFT JOIN ",hosxp,".patient ON patient.hn=ipt.hn \
            LEFT JOIN ",hosxp,".sex ON sex.code=patient.sex \
            LEFT JOIN ",hosxp,".doctor dt ON dt.code=ipt.admdoctor \
            LEFT JOIN ",hosxp,".roomno ON roomno.roomno=iptadm.roomno \
            LEFT JOIN ",hosxp,".an_stat aa ON aa.an=ipt.an \
            LEFT JOIN ",hosxp,".ward w ON w.ward=ipt.ward \
            LEFT JOIN ",hosxp,".dchtype dc1 ON dc1.dchtype=ipt.dchtype \
            LEFT JOIN ",hosxp,".dchstts dc2 ON dc2.dchstts=ipt.dchstts \
            LEFT JOIN ",hosxp,".doctor di ON di.code=ipt.incharge_doctor \
            LEFT JOIN ",hosxp,".pttype ptt ON ptt.pttype=ipt.pttype \
            LEFT JOIN ",kphis,".ipd_doctor_in_charge ipd_dr ON ipd_dr.an=ipt.an AND ipd_dr.activated='on' \
            LEFT JOIN ",hosxp,".doctor d3 ON d3.`code`=ipd_dr.doctor \
            LEFT JOIN ",kphis,".ipd_ward_passcode wp ON wp.ward=ipt.ward \
            LEFT JOIN ",kphis,".opd_er_order_master om ON om.vn=ipt.vn"
    ].concat()
}

// [ MONITOR DRAFT ]
//
// SELECT ia.action_id,dud.monitor_status,dud.monitor_count,dud.monitor_duration,COUNT(im.monitor_id) AS m_count,TIMESTAMPDIFF(MINUTE,TIMESTAMP(ia.action_date, ia.action_time),MAX(im.monitor_datetime)) AS m_duration,
//   (SELECT monitor_abnormal FROM kphis_extra.ipd_nurse_index_monitor WHERE action_id=ia.action_id AND monitor_abnormal IS NOT NULL AND monitor_datetime IS NOT NULL ORDER BY monitor_datetime DESC LIMIT 1) AS monitor_abnormal
// FROM kphis.ipd_nurse_index_action ia
//   LEFT JOIN kphis_extra.ipd_nurse_index_monitor im ON im.action_id=ia.action_id AND im.monitor_abnormal IS NOT NULL AND im.monitor_datetime IS NOT NULL
//   LEFT JOIN kphis.ipd_nurse_index_plan ip ON ip.plan_id=ia.plan_id
//   LEFT JOIN kphis.ipd_order_item oi ON oi.order_item_id=ip.order_item_id
//   LEFT JOIN kphis.kphis_drug_use_duration dud ON dud.icode=oi.icode
// WHERE ia.an='660001509' AND ia.action_date IS NOT NULL AND ia.action_time IS NOT NULL
// GROUP BY ia.action_id
//   HAVING monitor_abnormal='Y' OR (monitor_status='Y' AND ((monitor_count > 0 AND m_count=0) OR
//    (monitor_abnormal='N' AND (monitor_count > m_count OR monitor_duration IS NULL OR monitor_duration > m_duration))));