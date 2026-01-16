---
name: perplexity-cli
description: |
  Perplexity AI CLI for web search, Q&A, reasoning, and deep research.
  Use when: (1) Need real-time web information or recent news, (2) Research topics requiring citations,
  (3) Complex reasoning with web grounding, (4) Academic or SEC filings search.
  Commands: ask (general Q&A), search (web search with sources), reason (step-by-step analysis), research (deep investigation).
---

# Perplexity CLI

CLI tool for Perplexity AI API with web search, reasoning, and research capabilities.

## Command Selection Guide

| Need | Command | Model |
|------|---------|-------|
| Quick factual answer | `ask` | sonar |
| Web search with sources | `search` | sonar |
| Complex analysis | `reason` | sonar-reasoning-pro |
| Deep investigation | `research` | sonar-deep-research |
| Higher quality response | `ask -m sonar-pro` | sonar-pro |

### When to Use Each Command

**`ask`** - General questions, quick facts, explanations
```bash
perplexity-cli ask "What is quantum computing?"
perplexity-cli ask "Explain the difference between REST and GraphQL" --system "Be concise"
```

**`search`** - Current events, news, web information with citations
```bash
perplexity-cli search "latest AI regulations 2026" --recency week
perplexity-cli search "React 19 new features" --related --domains react.dev,github.com
```

**`reason`** - Step-by-step analysis, problem solving, logical reasoning
```bash
perplexity-cli reason "Should I use microservices or monolith for a startup MVP?"
perplexity-cli reason "Analyze pros and cons of Rust vs Go for CLI tools"
```

**`research`** - Comprehensive investigation, academic research, detailed reports
```bash
perplexity-cli research "Impact of AI on software development jobs" --effort high
perplexity-cli research "Comparison of vector databases" --effort medium
```

## Key Options

| Option | Description |
|--------|-------------|
| `--stream` | Real-time streaming output |
| `--json` | JSON output format |
| `-m, --model` | Model: sonar, sonar-pro, sonar-reasoning-pro, sonar-deep-research |
| `--system` | Custom system prompt |
| `--search-mode` | web (default), academic, sec |
| `--recency` | day, week, month, year |
| `--domains` | Comma-separated domain filter |
| `--related` | Include related questions |
| `--images` | Include images in search |
| `--effort` | Research effort: low, medium, high |

## Search Modes

- **web**: General web search (default)
- **academic**: Prioritize scholarly sources, research papers
- **sec**: Prioritize SEC filings, financial documents

```bash
perplexity-cli ask "Recent studies on LLM hallucination" --search-mode academic
perplexity-cli ask "Apple Q4 2025 earnings" --search-mode sec
```

## Configuration

```bash
# Initialize config
perplexity-cli config init

# Show config (API key masked)
perplexity-cli config show

# Config location
perplexity-cli config path
```

Environment variable: `PERPLEXITY_API_KEY`
