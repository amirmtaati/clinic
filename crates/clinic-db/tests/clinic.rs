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
