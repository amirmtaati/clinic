#![allow(clippy::indexing_slicing, clippy::unwrap_used)]
use clinic_db::Database;
use serde_json::{json, Value};
use tempfile::tempdir;

fn run(db: &mut Database, v: Value) -> Result<Value, clinic_db::Error> {
    let request = serde_json::from_value(v).unwrap();
    db.execute(&request, 1000)
        .map(|result| serde_json::to_value(result).unwrap())
}

#[test]
fn patient_to_payment_is_atomic() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let mut db = Database::open(&dir.path().join("test.db"), &[17; 32], dir.path())?;
    let patient = json!({"op":"save_patient","first_name":" علي ","last_name":"كیانی","phone":"۰۹۱۲۳۴۵۶۷۸۹","code_melli":"۰۰۱۲۳۴۵۶۷۹","notes":""});
    assert_eq!(run(&mut db, patient.clone())?["id"], "A1");
    assert_eq!(run(&mut db, patient)?["duplicate"], true);
    for q in ["علی", "کیانی", "۹۱۲", "A۱", "۱۲۳۴"] {
        let found = run(
            &mut db,
            json!({"op":"patients","query":q,"archived":false,"offset":0}),
        )?;
        assert_eq!(found["rows"][0]["first_name"], "علی");
    }
    let item = run(
        &mut db,
        json!({"op":"save_item","name":"item","unit":"box","threshold":1,"active":true}),
    )?["id"]
        .clone();
    run(
        &mut db,
        json!({"op":"movement","item":item,"kind":"purchase","delta":3,"cost":"150"}),
    )?;
    let mut service = json!({"op":"save_service","name":"service","price":"250","active":true,"items":[{"item":item,"quantity":2}]});
    let id = run(&mut db, service.clone())?["id"].clone();
    let visit = json!({"op":"schedule","patient":"A1","start":1100,"duration":30,"notes":"","lines":[{"service":id,"quantity":2}]});
    assert_eq!(run(&mut db, visit.clone())?["id"], "V-000001");
    assert_eq!(run(&mut db, visit)?["overlap"], true);
    service["id"] = id;
    service["price"] = json!("999");
    run(&mut db, service)?;
    let complete = json!({"op":"complete","visit":"V-000001","discount":"50"});
    assert!(run(&mut db, complete.clone()).is_err());
    for status in ["checked_in", "in_progress"] {
        run(
            &mut db,
            json!({"op":"transition","visit":"V-000001","status":status}),
        )?;
    }
    assert!(run(&mut db, complete.clone()).is_err());
    let items = json!({"op":"items","low":true,"offset":0});
    assert_eq!(run(&mut db, items.clone())?["rows"], json!([]));
    let mut corrected = complete.clone();
    corrected["items"] = json!([{"item":item,"quantity":2}]);
    corrected["discount"] = json!("501");
    assert!(run(&mut db, corrected.clone()).is_err());
    assert_eq!(run(&mut db, items.clone())?["rows"], json!([]));
    corrected["discount"] = json!("50");
    assert_eq!(run(&mut db, corrected)?["id"], "B-000001");
    assert!(run(&mut db, complete).is_err());
    assert_eq!(run(&mut db, items)?["rows"][0]["quantity"], 1);
    let mut payment =
        json!({"op":"pay","bill":"B-000001","amount":"300","method":"card","paid_at":1000});
    assert_eq!(run(&mut db, payment.clone())?["id"], "P-000001");
    assert!(run(&mut db, payment.clone()).is_err());
    let report = json!({"op":"finance","from":0,"to":2000});
    let r = run(&mut db, report.clone())?;
    assert_eq!(r["billed"], "450");
    assert_eq!(r["collected"], "300");
    assert_eq!(r["outstanding"], "150");
    assert_eq!(r["cogs"], "100");
    assert_eq!(r["net"], "150");
    payment["amount"] = json!("150");
    assert_eq!(run(&mut db, payment)?["id"], "P-000002");
    assert_eq!(run(&mut db, report)?["outstanding"], "0");
    db.write(|tx| {
        for sql in [
            "DELETE FROM stock_movements",
            "UPDATE stock_movements SET delta=9",
            "UPDATE bills SET total_due=0",
            "DELETE FROM bill_lines",
            "DELETE FROM payments",
        ] {
            assert!(tx.execute(sql, []).is_err());
        }
        Ok(())
    })?;
    Ok(())
}

#[test]
fn archived_patient_manual_bill_void_and_expenses() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let mut db = Database::open(&dir.path().join("clinic.db"), &[3; 32], dir.path())?;
    let provider = run(
        &mut db,
        json!({"op":"save_provider","name":"test","active":true}),
    )?["id"]
        .clone();
    let patient = json!({"op":"save_patient","first_name":"test","last_name":"name","code_melli":"0012345611","phone":"09123456789","notes":"","provider":provider,"member":"۱۲"});
    run(&mut db, patient.clone())?;
    let service=run(&mut db,json!({"op":"save_service","name":"service","active":true,"items":[],"price":"۹۰۰۷۱۹۹۲۵۴۷۴۰۹۹۳"}))?["id"].clone();
    let request = json!({"op":"issue","patient":"A1","lines":[{"service":service,"quantity":1}],"discount":"1"});
    run(&mut db, request.clone())?;
    let receipt = run(&mut db, json!({"op":"receipt","bill":"B-000001"}))?;
    assert_eq!(receipt["lines"][0]["price"], "9007199254740993");
    assert_eq!(receipt["bill"]["status"], "unpaid");
    assert!(run(&mut db, json!({"op":"void","bill":"B-000001","reason":" "})).is_err());
    run(
        &mut db,
        json!({"op":"void","bill":"B-000001","reason":"correction"}),
    )?;
    assert!(run(
        &mut db,
        json!({"op":"pay","bill":"B-000001","amount":"1","method":"cash","paid_at":1000})
    )
    .is_err());
    let bills = run(
        &mut db,
        json!({"op":"bills","patient":"A1","status":"void","from":0,"to":1001,"offset":0}),
    )?;
    assert_eq!(bills["rows"][0]["status"], "void");
    run(
        &mut db,
        json!({"op":"expense","category":"rent","amount":"125","incurred_at":999}),
    )?;
    let report = run(&mut db, json!({"op":"finance","from":999,"to":1001}))?;
    assert_eq!(report["net"], "-125");
    assert_eq!(report["billed"], "0");
    assert_eq!(report["expenses"][0]["value"], "125");
    assert_eq!(
        run(&mut db, json!({"op":"finance","from":0,"to":999}))?["operating"],
        "0"
    );
    run(&mut db, json!({"op":"archive","patient":"A1"}))?;
    assert!(run(&mut db, request).is_err());
    assert_eq!(run(&mut db, patient)?["duplicate"], true);
    assert_eq!(
        run(
            &mut db,
            json!({"op":"patients","query":"","archived":true,"offset":0})
        )?["rows"][0]["member"],
        "12"
    );
    Ok(())
}

#[test]
fn empty_visits_and_non_overlapping_slots() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let mut db = Database::open(&dir.path().join("clinic.db"), &[3; 32], dir.path())?;
    run(
        &mut db,
        json!({"op":"save_patient","first_name":"test","last_name":"name","code_melli":"0012345611","phone":"09123456789","notes":""}),
    )?;
    for start in [1000, 1600] {
        assert_eq!(
            run(
                &mut db,
                json!({"op":"schedule","patient":"A1","start":start,"duration":10,"notes":"","lines":[]})
            )?["overlap"],
            false
        );
    }
    let moved = run(
        &mut db,
        json!({"op":"reschedule","visit":"V-000002","start":1599,"duration":10}),
    )?;
    assert_eq!(moved["overlap"], true);
    run(
        &mut db,
        json!({"op":"transition","status":"cancelled","visit":"V-000002","reason":"test"}),
    )?;
    for status in ["checked_in", "in_progress"] {
        run(
            &mut db,
            json!({"op":"transition","visit":"V-000001","status":status}),
        )?;
    }
    assert!(run(
        &mut db,
        json!({"op":"transition","visit":"V-000001","status":"completed"})
    )
    .is_err());
    run(
        &mut db,
        json!({"op":"complete","visit":"V-000001","discount":"0"}),
    )?;
    let visits = run(
        &mut db,
        json!({"op":"visits","from":0,"to":2000,"offset":0}),
    )?;
    assert_eq!(visits["rows"][0]["status"], "completed");
    assert_eq!(visits["rows"][1]["status"], "cancelled");
    assert_eq!(
        run(&mut db, json!({"op":"bills","from":0,"to":2000,"offset":0}))?["rows"],
        json!([])
    );
    Ok(())
}

#[test]
fn trends_split_on_tehran_midnight() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let mut db = Database::open(&dir.path().join("trend.db"), &[5; 32], dir.path())?;
    let local = run(
        &mut db,
        json!({"op":"local_time","year":1405,"month":1,"day":1,"minute":0}),
    )?;
    assert_eq!(local["seconds"], 1_774_038_600);
    for (amount, at) in [("50", 1_774_038_599), ("25", 1_774_038_600)] {
        run(
            &mut db,
            json!({"op":"expense","amount":amount,"category":"rent","incurred_at":at}),
        )?;
    }
    let points = run(
        &mut db,
        json!({"op":"trend","from":1_774_038_580,"to":1_774_038_601,"unit":"month"}),
    )?;
    assert_eq!(points["rows"][0]["net"], "-50");
    assert_eq!(points["rows"][1]["net"], "-25");
    assert_eq!(points["rows"][1]["date"], "1405-01-01");
    Ok(())
}
