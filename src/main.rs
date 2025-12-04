#[macro_use]
extern crate rocket;

mod netcdf3;

use netcdf3::{parse_netcdf3, write_netcdf3};

use rocket::data::{Data, ToByteUnit};
use rocket::http::Status;
use rocket::serde::{json::Json, Deserialize, Serialize};
use rocket::State;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct NetCDFParts {
    part_a: Option<Vec<u8>>,
    part_b: Option<Vec<u8>>,
}

type Storage = Arc<Mutex<HashMap<String, NetCDFParts>>>;

#[derive(Serialize, Deserialize)]
struct Response {
    message: String,
}

#[post("/part_a?<name>", data = "<data>")]
async fn upload_part_a(
    name: String,
    data: Data<'_>,
    storage: &State<Storage>,
) -> Result<Json<Response>, Status> {
    let bytes = data
        .open(10.mebibytes())
        .into_bytes()
        .await
        .map_err(|_| Status::PayloadTooLarge)?;

    if !bytes.is_complete() {
        return Err(Status::PayloadTooLarge);
    }

    let file_data = bytes.into_inner();

    let mut guard = storage.lock().unwrap();
    let entry = guard.entry(name.clone()).or_insert(NetCDFParts {
        part_a: None,
        part_b: None,
    });
    entry.part_a = Some(file_data);

    Ok(Json(Response {
        message: format!("Part A for '{}' uploaded successfully", name),
    }))
}

#[post("/part_b?<name>", data = "<data>")]
async fn upload_part_b(
    name: String,
    data: Data<'_>,
    storage: &State<Storage>,
) -> Result<Json<Response>, Status> {
    let bytes = data
        .open(10.mebibytes())
        .into_bytes()
        .await
        .map_err(|_| Status::PayloadTooLarge)?;

    if !bytes.is_complete() {
        return Err(Status::PayloadTooLarge);
    }

    let file_data = bytes.into_inner();

    let mut guard = storage.lock().unwrap();
    let entry = guard.entry(name.clone()).or_insert(NetCDFParts {
        part_a: None,
        part_b: None,
    });
    entry.part_b = Some(file_data);

    Ok(Json(Response {
        message: format!("Part B for '{}' uploaded successfully", name),
    }))
}

#[rocket::get("/read?<name>")]
async fn read_combined(
    name: String,
    storage: &State<Storage>,
) -> Result<(Status, Vec<u8>), Status> {
    let (part_a_bytes, part_b_bytes) = {
        let guard = storage.lock().unwrap();
        let parts = guard.get(&name).ok_or(Status::NotFound)?;

        let a = parts.part_a.clone().ok_or(Status::BadRequest)?;
        let b = parts.part_b.clone().ok_or(Status::BadRequest)?;
        (a, b)
    };

    let file_a = parse_netcdf3(&part_a_bytes).map_err(|e| {
        eprintln!("Error parsing part A: {e}");
        Status::BadRequest
    })?;

    let file_b = parse_netcdf3(&part_b_bytes).map_err(|e| {
        eprintln!("Error parsing part B: {e}");
        Status::BadRequest
    })?;

    let mut merged = file_a.clone();
    merged.merge(file_b.clone());

    println!(" PART A (READABLE) ");
    println!("{:#?}", file_a);

    println!(" PART B (READABLE) ");
    println!("{:#?}", file_b);

    println!(" MERGED (READABLE) ");
    println!("{:#?}", merged);

    let merged_bytes = write_netcdf3(&merged).map_err(|e| {
        eprintln!("Error writing merged NetCDF-3: {e}");
        Status::InternalServerError
    })?;

    Ok((Status::Ok, merged_bytes))
}


#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(Arc::new(Mutex::new(HashMap::<String, NetCDFParts>::new())))
        .mount("/", routes![upload_part_a, upload_part_b, read_combined])
}
