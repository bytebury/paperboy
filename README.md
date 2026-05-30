# paperboy 📰

A microservice you can use to send emails on your behalf, written in Rust on
top of [lettre](https://github.com/lettre/lettre) and [axum](https://github.com/tokio-rs/axum).

Paperboy follows the same pattern as [geodude](https://github.com/bytebury/geodude):

- an **HTTP microservice** that owns your SMTP credentials and sends mail, and
- a **Rust client crate** (SDK) that other services use to ask it to send mail.

The pattern is: deploy one paperboy server somewhere, then (eventually)
`cargo add paperboy` in every other Rust service that needs to send email. The
server keeps the SMTP credentials in one place; clients just make HTTP calls.

> **Status:** the server (this crate's `server` feature) is implemented. The
> client SDK is scaffolded behind the `client` feature and will land later,
> mirroring geodude's `client.rs`.

## API

### `POST /send`

Protected by a bearer token. Send the shared secret from `PAPERBOY_API_TOKEN`
as `Authorization: Bearer <token>`.

Request body:

```json
{
  "subject": "Hello from paperboy",
  "body": "<h1>Hi!</h1><p>This one is HTML.</p>",
  "html": true,
  "to": ["alice@example.com", "Bob <bob@example.com>"],
  "cc": ["carol@example.com"],
  "from": "Paperboy <noreply@example.com>",
  "attachments": [
    {
      "filename": "invoice.pdf",
      "content_type": "application/pdf",
      "content": "JVBERi0xLjQKJ..."
    }
  ]
}
```

| Field         | Required | Notes                                                                   |
| ------------- | -------- | ----------------------------------------------------------------------- |
| `subject`     | yes      | The subject line.                                                       |
| `body`        | yes      | The message body. Plain text unless `html` is `true`.                   |
| `to`          | yes      | One or more recipients. Bare (`a@b.com`) or named (`Name <a@b.com>`).   |
| `cc`          | no       | Carbon-copy recipients. Defaults to empty.                             |
| `from`        | no       | Overrides the server's `SMTP_FROM` for this message.                    |
| `html`        | no       | Send `body` as `text/html` instead of `text/plain`. Defaults to `false`.|
| `attachments` | no       | Files to attach. `content` is the file's bytes, base64-encoded.        |

Example:

```sh
curl -X POST http://localhost:8080/send \
  -H "Authorization: Bearer $PAPERBOY_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{
    "subject": "Hello",
    "body": "Sent by paperboy.",
    "to": ["alice@example.com", "bob@example.com"]
  }'
```

Success returns `200`:

```json
{ "status": "sent", "message": "delivered to 2 recipient(s)" }
```

Errors return `{ "error": "..." }` with an appropriate status (`400` for bad
input, `401` for a bad/missing token, `502` if the upstream SMTP send fails).

### `GET /health`

Unauthenticated liveness check; returns `ok`.

## Configuration

All configuration is via environment variables. For local development, copy
them into a `.env` file — `dev.sh` generates a template on first run, and `.env`
is gitignored so credentials never get committed.

| Variable             | Required | Default    | Purpose                                                                |
| -------------------- | -------- | ---------- | ---------------------------------------------------------------------- |
| `PAPERBOY_API_TOKEN` | yes      | —          | Shared secret required as `Authorization: Bearer <token>` on `/send`.  |
| `SMTP_HOST`          | yes      | —          | SMTP server hostname.                                                  |
| `SMTP_PORT`          | no       | `587`      | SMTP server port.                                                      |
| `SMTP_USERNAME`      | no       | —          | SMTP username. Omit (with `SMTP_PASSWORD`) to send unauthenticated.    |
| `SMTP_PASSWORD`      | no       | —          | SMTP password.                                                         |
| `SMTP_FROM`          | no\*     | —          | Default From address. \*Required unless every request supplies `from`. |
| `SMTP_ENCRYPTION`    | no       | `starttls` | `starttls` (587), `tls` (465), or `none` (local relay only).          |
| `PORT`               | no       | `8080`     | Port the HTTP server listens on.                                       |

## Cargo features

| Feature  | Default | Purpose                                                                             |
| -------- | ------- | ----------------------------------------------------------------------------------- |
| `client` | yes     | Reserved for the HTTP client SDK (lands later). Pulls in `reqwest` + `serde_json`.  |
| `server` | no      | Builds the paperboy server binary; pulls in axum, tokio, tracing, dotenvy, lettre.  |

Run the server locally with `cargo run --no-default-features --features server`.
The Dockerfile and `dev.sh` already pass these flags.

## Development mode

```sh
./dev.sh
```

This generates a `.env` template (if missing) and runs the server under
`cargo watch`, rebuilding on changes.

## Building

```sh
cargo build --release --no-default-features --features server
```

## Deploying

Paperboy ships as a Docker image. Build it and set the environment variables
above in your platform's variables/secrets configuration:

```sh
docker build -t paperboy .
docker run -p 8080:8080 --env-file .env paperboy
```
