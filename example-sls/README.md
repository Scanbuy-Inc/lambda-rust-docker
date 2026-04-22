# hello — Rust Lambda (Serverless Framework)

HTTP API Lambda function built with Rust, deployed via Serverless Framework.

## Requirements

- [Rust](https://rustup.rs/)
- [Node.js](https://nodejs.org/) (for Serverless)
- [Docker](https://www.docker.com/) (for build image)
- AWS credentials configured

## Setup

```bash
npm install
```

## Deploy

```bash
serverless deploy
```

## Test

```bash
curl https://<api-id>.execute-api.us-west-2.amazonaws.com/hello
# {"status_code":200,"body":"Hello, world!"}

curl https://<api-id>.execute-api.us-west-2.amazonaws.com/hello?name=Fenil
# {"status_code":200,"body":"Hello, Fenil!"}
```

## Remove

```bash
serverless remove
```

## Stack

| Item | Value |
|------|-------|
| Runtime | `provided.al2023` |
| Region | `us-west-2` |
| Build image | `public.ecr.aws/u6y4s3w1/lambda-rust:latest` |
| Rust version | 1.95.0 |
| Trigger | HTTP API GET `/hello` |
