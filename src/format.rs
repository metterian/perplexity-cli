use crate::perplexity::ChatResponse;

pub fn print_response(response: &ChatResponse, as_json: bool) {
    if as_json {
        if let Ok(json) = serde_json::to_string_pretty(response) {
            println!("{}", json);
        }
        return;
    }

    if let Some(choice) = response.choices.first() {
        if let Some(message) = &choice.message {
            println!("{}", message.content);
        }
    }

    if let Some(citations) = &response.citations {
        if !citations.is_empty() {
            println!("\n--- Citations ---");
            for (i, citation) in citations.iter().enumerate() {
                println!("[{}] {}", i + 1, citation);
            }
        }
    }

    if let Some(search_results) = &response.search_results {
        if !search_results.is_empty() {
            println!("\n--- Sources ---");
            for result in search_results {
                if let (Some(title), Some(url)) = (&result.title, &result.url) {
                    println!("• {} ({})", title, url);
                }
            }
        }
    }

    if let Some(related) = &response.related_questions {
        if !related.is_empty() {
            println!("\n--- Related Questions ---");
            for question in related {
                println!("• {}", question);
            }
        }
    }

    if let Some(images) = &response.images {
        if !images.is_empty() {
            println!("\n--- Images ---");
            for img in images {
                println!("• {}", img.url);
            }
        }
    }

    if let Some(usage) = &response.usage {
        eprintln!(
            "\n[Tokens: {} prompt, {} completion, {} total]",
            usage.prompt_tokens, usage.completion_tokens, usage.total_tokens
        );
    }
}

pub fn print_stream_footer(response: &ChatResponse) {
    println!();

    if let Some(citations) = &response.citations {
        if !citations.is_empty() {
            println!("\n--- Citations ---");
            for (i, citation) in citations.iter().enumerate() {
                println!("[{}] {}", i + 1, citation);
            }
        }
    }

    if let Some(search_results) = &response.search_results {
        if !search_results.is_empty() {
            println!("\n--- Sources ---");
            for result in search_results {
                if let (Some(title), Some(url)) = (&result.title, &result.url) {
                    println!("• {} ({})", title, url);
                }
            }
        }
    }

    if let Some(related) = &response.related_questions {
        if !related.is_empty() {
            println!("\n--- Related Questions ---");
            for question in related {
                println!("• {}", question);
            }
        }
    }

    if let Some(usage) = &response.usage {
        eprintln!(
            "\n[Tokens: {} prompt, {} completion, {} total]",
            usage.prompt_tokens, usage.completion_tokens, usage.total_tokens
        );
    }
}
