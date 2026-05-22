
mod models;
use aws_sdk_dynamodb::Client;
use lambda_http::{
    service_fn,
    Body,
    Request,
    RequestExt,
    Response,
    Error,
};
use serde::{Deserialize,Serialize};
use serde_json::json;
use uuid::Uuid;
use models::user::User;
use std::error::Error as StdError;

fn extract_user_id(request: &Request) -> Result<String, Box<dyn StdError + Send + Sync>> {
    // Try to get from path parameters (API Gateway)
    if let Some(id) = request.path_parameters().first("id") {
        return Ok(id.to_string());
    }
    
    // Fallback to path extraction (local testing)
    let id = request.uri().path()
        .replace("/users/", "")
        .trim()
        .to_string();
    
    if id.is_empty() {
        return Err("Missing user ID in path".into());
    }
    
    Ok(id)
}
#[tokio::main]
async fn main() ->Result<(),Error>{
    lambda_http::run(service_fn(handler)).await?;
    Ok(())
}
async fn handler(request:Request)-> Result<Response<Body>,Error>{
    match handle_request(request).await {
        Ok(response) => Ok(response),
        Err(e) => {
            eprintln!("Handler error: {}", e);
            Ok(Response::builder()
                .status(500)
                .body(format!("Error: {}", e).into())
                .map_err(Box::new)?)
        }
    }
}

async fn handle_request(request:Request) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
    let client = Client::new(&config);
    
    match (request.method().as_str(), request.uri().path()) {
        ("GET", path) if path.ends_with("/health") => {
            health_check().await
        },
        ("POST", path) if path.ends_with("/users") => {
            create_user(request, client).await
        },
        ("GET", path) if path.ends_with("/users") => {
            list_users(client).await
        },
        ("GET", path) if path.contains("/users/") => {
            get_user(request, client).await
        },
        ("DELETE", path) if path.contains("/users/") => {
            delete_user(request, client).await
        },
        ("PUT", path) if path.contains("/users/") => {
            update_user(request, client).await
        },
        _ => {
            Ok(Response::builder()
                .status(404)
                .body("Not Found".into())
                .map_err(Box::new)?)
        }
    }
}


#[derive(Deserialize,Serialize)]
struct CreateUserRequest {
    name: String,
    email: String,
}

async fn health_check() -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    Ok(Response::builder()
        .status(200)
        .body(json!({"status": "ok"}).to_string().into())
        .map_err(|e| format!("Failed to build response: {}", e))?)
}

async fn create_user(request: Request, client: Client) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    let body_bytes = request.body();
    
    let user: CreateUserRequest = serde_json::from_slice(&body_bytes)
        .map_err(|e| format!("Failed to parse request body: {}", e))?;
    
    let user_id = Uuid::new_v4().to_string();
    let user: User = User {
        id: user_id.clone().into(),
        name: user.name,
        email: user.email,
    };
    
    match client.put_item()
        .table_name("users")
        .item("id", aws_sdk_dynamodb::types::AttributeValue::S(user_id.clone()))
        .item("name", aws_sdk_dynamodb::types::AttributeValue::S(user.name.clone()))
        .item("email", aws_sdk_dynamodb::types::AttributeValue::S(user.email.clone()))
        .send()
        .await
    {
        Ok(_) => {
            Ok(Response::builder()
                .status(201)
                .body(json!({"id": user_id}).to_string().into())
                .map_err(|e| format!("Failed to build response: {}", e))?)
        },
        Err(e) => {
            let error_msg = format!("Failed to create user: {:?}", e);
            eprintln!("[ERROR] {}", error_msg);
            Err(error_msg.into())
        }
    }
}
async fn list_users(
    client: Client,
) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    let result = client
        .scan()
        .table_name("users")
        .send()
        .await
        .map_err(|e| {
            let error_msg = format!("Failed to list users: {:?}", e);
            eprintln!("[ERROR] {}", error_msg);
            error_msg
        })?;

    let mut users = vec![];
    if let Some(items) = result.items {
        for item in items {
            let mut json_item = serde_json::json!({});
            for (key, attr_val) in item {
                json_item[key] = match attr_val {
                    aws_sdk_dynamodb::types::AttributeValue::S(s) => serde_json::json!(s),
                    _ => serde_json::json!(null),
                };
            }
            users.push(json_item);
        }
    }

    Ok(Response::builder()
        .status(200)
        .body(json!(users).to_string().into())
        .map_err(|e| format!("Failed to build response: {}", e))?)
}

async fn get_user(
    request: Request,
    client: Client,
) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {

    let id = extract_user_id(&request)?;

    let result = client
        .get_item()
        .table_name("users")
        .key(
            "id",
            aws_sdk_dynamodb::types::AttributeValue::S(id.clone()),
        )
        .send()
        .await
        .map_err(|e| {
            let error_msg = format!("Failed to get user {}: {:?}", id, e);
            eprintln!("[ERROR] {}", error_msg);
            error_msg
        })?
        .item;

    match result {
        Some(item) => {
            let mut json_item = serde_json::json!({});
            for (key, attr_val) in item {
                json_item[key] = match attr_val {
                    aws_sdk_dynamodb::types::AttributeValue::S(s) => serde_json::json!(s),
                    _ => serde_json::json!(null),
                };
            }
            Ok(Response::builder()
                .status(200)
                .body(json_item.to_string().into())
                .map_err(|e| format!("Failed to build response: {}", e))?)
        },
        None => {
            Ok(Response::builder()
                .status(404)
                .body("User not found".into())
                .map_err(|e| format!("Failed to build response: {}", e))?)
        }
    }
}
async fn delete_user(
    request: Request,
    client: Client,
) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    let id = extract_user_id(&request)?;

    // Check if user exists first
    let user_exists = client
        .get_item()
        .table_name("users")
        .key(
            "id",
            aws_sdk_dynamodb::types::AttributeValue::S(id.clone()),
        )
        .send()
        .await
        .map_err(|e| {
            let error_msg = format!("Failed to check user {}: {:?}", id, e);
            eprintln!("[ERROR] {}", error_msg);
            error_msg
        })?
        .item
        .is_some();

    if !user_exists {
        return Ok(Response::builder()
            .status(404)
            .body("User not found".into())
            .map_err(|e| format!("Failed to build response: {}", e))?);
    }

    // Delete the user
    client
        .delete_item()
        .table_name("users")
        .key(
            "id",
            aws_sdk_dynamodb::types::AttributeValue::S(id.clone()),
        )
        .send()
        .await
        .map_err(|e| {
            let error_msg = format!("Failed to delete user {}: {:?}", id, e);
            eprintln!("[ERROR] {}", error_msg);
            error_msg
        })?;

    Ok(Response::builder()
        .status(204)
        .body(Body::Empty)
        .map_err(|e| format!("Failed to build response: {}", e))?)
}   
async fn update_user(
    request: Request,
    client: Client,
) -> Result<Response<Body>, Box<dyn StdError + Send + Sync>> {
    let id = extract_user_id(&request)?;

    let body_bytes = request.body();
    
    let user: CreateUserRequest = serde_json::from_slice(&body_bytes)
        .map_err(|e| format!("Failed to parse request body: {}", e))?;

    client
        .update_item()
        .table_name("users")
        .key(
            "id",
            aws_sdk_dynamodb::types::AttributeValue::S(id.clone()),
        )
        .update_expression("SET #name = :name, #email = :email")
        .expression_attribute_names("#name", "name")
        .expression_attribute_names("#email", "email")
        .expression_attribute_values(":name", aws_sdk_dynamodb::types::AttributeValue::S(user.name.clone()))
        .expression_attribute_values(":email", aws_sdk_dynamodb::types::AttributeValue::S(user.email.clone()))
        .send()
        .await
        .map_err(|e| {
            let error_msg = format!("Failed to update user {}: {:?}", id, e);
            eprintln!("[ERROR] {}", error_msg);
            error_msg
        })?;

    Ok(Response::builder()
        .status(200)
        .body(json!({"id": id}).to_string().into())
        .map_err(|e| format!("Failed to build response: {}", e))?)
}