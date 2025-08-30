use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, RequestMode, Headers, Response};
use serde_json::json;

#[wasm_bindgen]
pub async fn fetch_caption(prompt: String) -> String {
    // ========================================
    // INSERT YOUR PERPLEXITY API KEY HERE:
    // ========================================
    let api_key = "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"; // Replace with your actual API key (starts with pplx-)
    
    let url = "https://api.perplexity.ai/chat/completions";

    // Create the request body with the correct model name
    let body = json!({
        "model": "sonar",
        "messages": [
            {
                "role": "user",
                "content": format!("Create a funny meme caption for: {}", prompt)
            }
        ],
        "max_tokens": 100,
        "temperature": 0.7
    }).to_string();

    // Create headers first
    let headers = Headers::new().unwrap();
    headers.set("Content-Type", "application/json").unwrap();
    headers.set("Authorization", &format!("Bearer {}", api_key)).unwrap();

    // Create request options
    let mut opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body));
    opts.set_mode(RequestMode::Cors);
    opts.set_headers(&headers);

    // Create the request
    let request = Request::new_with_str_and_init(url, &opts);
    
    let request = match request {
        Ok(req) => req,
        Err(_) => return "Failed to create request".into(),
    };

    // Make the fetch call
    let window = web_sys::window().unwrap();
    let resp_value = JsFuture::from(window.fetch_with_request(&request)).await;

    match resp_value {
        Ok(resp) => {
            let resp: Response = resp.dyn_into().unwrap();
            
            // Check if the response is ok
            if !resp.ok() {
                return format!("HTTP Error: {}", resp.status());
            }
            
            let text = JsFuture::from(resp.text().unwrap()).await;
            match text {
                Ok(js_text) => {
                    let response_text = js_text.as_string().unwrap_or("Failed to parse response".into());
                    
                    // Parse the JSON response to extract the caption
                    match parse_response(&response_text) {
                        Ok(caption) => caption,
                        Err(_) => response_text, // Return raw response if parsing fails
                    }
                },
                Err(_) => "Failed to read response text".into(),
            }
        }
        Err(_) => "Fetch failed".into(),
    }
}

// Helper function to parse the Perplexity API response
fn parse_response(response_text: &str) -> Result<String, serde_json::Error> {
    let parsed: serde_json::Value = serde_json::from_str(response_text)?;
    
    if let Some(choices) = parsed["choices"].as_array() {
        if let Some(first_choice) = choices.first() {
            if let Some(message) = first_choice["message"].as_object() {
                if let Some(content) = message["content"].as_str() {
                    return Ok(content.to_string());
                }
            }
        }
    }
    
    // Fallback to error message if available
    if let Some(error) = parsed["error"]["message"].as_str() {
        return Ok(format!("API Error: {}", error));
    }
    
    Ok("No caption generated".to_string())
}
 