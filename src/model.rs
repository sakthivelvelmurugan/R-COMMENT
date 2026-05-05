use serde::{Deserialize, Serialize}; // Importing necessary traits for serialization and deserialization

#[derive(Serialize)] // Automatically implement serialization for OpenAIRequest
pub struct OpenAIRequest {
    pub model: String, // The model to be used in the request
    pub messages: Vec<Message>, // A list of messages to be sent to the model
    pub temperature: f32, // Controls randomness in the model's output
    pub max_tokens: u32, // Maximum number of tokens to generate in the response
}

#[derive(Serialize, Deserialize, Clone)] // Implement serialization, deserialization, and cloning for Message
pub struct Message {
    pub role: String, // Role of the message sender (e.g., "user" or "assistant")
    pub content: String, // The actual content of the message
}

#[derive(Deserialize)] // Automatically implement deserialization for OpenAIResponse
pub struct OpenAIResponse {
    pub choices: Vec<Choice>, // A list of choices returned by the model
}

#[derive(Deserialize)] // Automatically implement deserialization for Choice
pub struct Choice {
    pub message: Message, // The message content for this choice
}