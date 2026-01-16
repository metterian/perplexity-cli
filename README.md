# perplexity-cli

A command-line interface for the Perplexity AI API with web search, reasoning, and deep research capabilities.

## Features

- **Ask**: General Q&A with web-grounded responses
- **Search**: Web search with citations and sources
- **Reason**: Step-by-step analysis using reasoning models
- **Research**: Deep investigation with comprehensive reports
- **Streaming**: Real-time response streaming
- **Multiple models**: sonar, sonar-pro, sonar-reasoning-pro, sonar-deep-research

## Installation

### From Source

```bash
git clone https://github.com/YOUR_USERNAME/perplexity-cli.git
cd perplexity-cli
cargo build --release
cp target/release/perplexity-cli ~/bin/
```

### Quick Install

```bash
./install.sh
```

## Configuration

### Initialize Config

```bash
perplexity-cli config init
```

### Environment Variable

```bash
export PERPLEXITY_API_KEY="pplx-xxxxxxxxxxxx"
```

### Config File Location

- macOS: `~/Library/Application Support/perplexity-cli/config.toml`
- Linux: `~/.config/perplexity-cli/config.toml`

## Usage

### Command Selection Guide

| Need | Command | Model |
|------|---------|-------|
| Quick factual answer | `ask` | sonar |
| Web search with sources | `search` | sonar |
| Complex analysis | `reason` | sonar-reasoning-pro |
| Deep investigation | `research` | sonar-deep-research |

### Ask - General Questions

```bash
# Simple question
perplexity-cli ask "What is quantum computing?"

# With system prompt
perplexity-cli ask "Explain Docker" --system "Be concise, use bullet points"

# Higher quality model
perplexity-cli ask "Complex topic" -m sonar-pro

# Academic sources
perplexity-cli ask "LLM hallucination research" --search-mode academic

# SEC filings
perplexity-cli ask "Apple Q4 earnings" --search-mode sec
```

### Search - Web Search with Citations

```bash
# Basic search
perplexity-cli search "latest AI news"

# With recency filter
perplexity-cli search "React 19 features" --recency week

# With domain filter
perplexity-cli search "TypeScript best practices" --domains github.com,dev.to

# Include related questions
perplexity-cli search "machine learning trends" --related

# Include images
perplexity-cli search "web design inspiration" --images
```

### Reason - Complex Analysis

```bash
# Architecture decision
perplexity-cli reason "Should I use microservices or monolith for a startup?"

# Comparison
perplexity-cli reason "Compare Rust vs Go for CLI development"

# Problem solving
perplexity-cli reason "How to optimize a slow PostgreSQL query?"
```

### Research - Deep Investigation

```bash
# Medium effort (default)
perplexity-cli research "Impact of AI on software jobs"

# High effort for comprehensive research
perplexity-cli research "Future of quantum computing" --effort high

# With custom system prompt
perplexity-cli research "Climate change solutions" --system "Focus on technology"
```

### Global Options

```bash
# Stream response in real-time
perplexity-cli ask "Explain AI" --stream

# Output as JSON
perplexity-cli search "news" --json

# Verbose mode
perplexity-cli ask "Hello" --verbose
```

## Models

| Model | Description | Best For |
|-------|-------------|----------|
| `sonar` | Fast, efficient | Quick answers, simple queries |
| `sonar-pro` | Higher quality | Complex questions, detailed responses |
| `sonar-reasoning-pro` | Step-by-step reasoning | Analysis, comparisons, problem-solving |
| `sonar-deep-research` | Comprehensive research | In-depth investigation, reports |

## Search Modes

| Mode | Description |
|------|-------------|
| `web` | General web search (default) |
| `academic` | Prioritize scholarly sources |
| `sec` | Prioritize SEC filings |

## Examples

```bash
# Get latest news with sources
perplexity-cli search "AI regulations 2026" --recency week --related

# Technical research
perplexity-cli research "best practices for Kubernetes security" --effort high

# Quick fact check
perplexity-cli ask "What is the population of Tokyo?"

# Code explanation
perplexity-cli ask "Explain async/await in JavaScript" --system "Include code examples"

# Financial research
perplexity-cli ask "NVIDIA stock performance" --search-mode sec
```

## License

MIT
