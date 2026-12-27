# Serverless Ingestion Engine

Serverless Ingestion Engine is a Python application on AWS that collects new posts from engineering blogs through RSS feeds and shares them on Discord.

I designed the engine so I can test a change from RSS to Discord with **one real article** before merging a pull request.

[View the architecture walkthrough](https://victoriacheng15.github.io/serverless-ingestion-engine/) to see how production and pull request runs deliver posts to Discord.

![Python](https://img.shields.io/badge/Python-3776AB?style=for-the-badge&logo=python&logoColor=white)
![AWS](https://img.shields.io/badge/AWS-232F3E?style=for-the-badge)
![Terraform](https://img.shields.io/badge/Terraform-844FBA?style=for-the-badge&logo=terraform&logoColor=white)
![GitHub Actions](https://img.shields.io/badge/GitHub%20Actions-2088FF?style=for-the-badge&logo=githubactions&logoColor=white)

## Production and Pull Request Testing

| Run | When it runs | What appears in Discord |
| :--- | :--- | :--- |
| Production | Every Tuesday and Friday | All new articles from enabled RSS feeds in the main channel |
| Pull request test | Automatically for changes to code, tests, feeds, dependencies, infrastructure, or the Dockerfile | One article per run in a separate test channel |

For other changes, I can add the `dev-test` label to request the same test. GitHub Actions runs the proposed change in a separate AWS environment. I can check that the article arrives and see exactly how the message looks without sending test notifications to the main channel.

| Production · All new articles | Pull request testing · One article per run |
| :--- | :--- |
| ![Multiple RSS articles in the ingestion-engine Discord channel](./docs/screenshots/prod-screenshot.png) | ![One article per test run on different dates in the bot-sandbox Discord channel](./docs/screenshots/pr-test-screenshot.png) |

## Why I Built It

I wanted one place to catch up on posts from Cloudflare, Kubernetes, and Datadog. I choose which RSS feeds to follow in [feeds.json](feeds.json).

- **Fewer repeat notifications** — The engine checks each link against a record of articles already shared.
- **Reliable delivery** — A queue holds posts when Discord limits how quickly messages can arrive. The engine retries failed deliveries and sets aside persistent failures for review.
- **Lower idle costs** — The feed reader runs twice a week and shuts down after each run. There’s no server to keep running between checks.

## How It Works

```mermaid
flowchart LR
    A["Read RSS feeds"] --> B["Queue articles"]
    B --> C{"Already shared?"}
    C -->|Yes| D["Skip"]
    C -->|No| E["Send to Discord"]
    E --> F["Record the link"]
```

## Architecture

I split the work between two AWS services. The Python app runs on Fargate to read RSS feeds, and Lambda sends new articles to Discord. A queue between them lets the feed reader finish even when Discord needs more time to accept messages.

![Serverless Ingestion Engine architecture showing how AWS services collect, queue, and deliver articles to Discord](architecture.png)

The AWS infrastructure for both environments is defined in Terraform configuration files.

## Local Development

With Git, Make, and Podman Compose installed, you can run the pipeline locally. LocalStack simulates AWS services. By default, notifications go to httpbin.org for testing.

```bash
git clone https://github.com/victoriacheng15/serverless-ingestion-engine.git
cd serverless-ingestion-engine
make compose-up
```

In a second terminal, run these commands from the project directory.

```bash
podman compose run --rm extractor
podman logs -f serverless-ingestion-engine-dispatcher
```

Press Ctrl+C to stop following the logs, then run `make compose-down` to shut down the local services.

## Further Reading

[Engine documentation](docs/README.md)
