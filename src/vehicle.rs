use axum::Json;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Vehicle {
    manufacturer : String, 
    model : String, 
    id :  Option<String> 
}

pub async fn vehicle_get()-> Json<Vehicle> {
    Json::from(
        Vehicle {
            manufacturer : "Bugatti".to_string(), 
            model : "chiron pur sport".to_string(), 
            id : Some(uuid::Uuid::new_v4().to_string()),
        }
    )
}
pub async fn vehicle_post(Json(mut v) : Json<Vehicle>) ->Json<Vehicle> {

    println!("manufacturer : {0}, model :{1}", v.manufacturer, v.model);
    v.id = Some(uuid::Uuid::new_v4().to_string());

    Json::from(v)
}
