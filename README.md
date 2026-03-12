# Tax Credit Discovery Engine Backend

Production-oriented Rust backend for CSV-driven tax credit analysis.

## Architecture

Client upload -> Axum API -> local file storage -> Redis queue -> worker -> Claude API -> PostgreSQL -> results API

There is also a tiny Next.js client in [/Users/vasu/Documents/Playground/tax_engine/frontend](/Users/vasu/Documents/Playground/tax_engine/frontend) for quick usability checks.

## Services

- API server: accepts uploads, JSON analysis requests, and job status lookups
- Worker: consumes Redis jobs, runs normalization and Claude analysis, stores results
- PostgreSQL: persists companies, jobs, and credit results
- Redis: queues background analysis jobs

## Environment

Copy `.env.example` to `.env` and fill in your Anthropic key.

## Run locally

```bash
cargo build
cargo test
```

Frontend dev server:

```bash
cd frontend
npm install
npm run dev
```

## Run with Docker

```bash
docker-compose up --build
```

This starts:

- API on `http://127.0.0.1:3000`
- Frontend on `http://127.0.0.1:3001`

## API examples

Health check:

```bash
curl http://localhost:3000/health
```

Upload CSVs:

```bash
curl -X POST http://localhost:3000/upload \
  -F company_id=company_123 \
  -F company_name="ABC Software" \
  -F payroll=@sample_data/payroll_sample.csv \
  -F expenses=@sample_data/expenses_sample.csv
```

Analyze normalized JSON directly:

```bash
curl -X POST http://localhost:3000/analyze \
  -H "Content-Type: application/json" \
  -d '{
    "company_id": "company_123",
    "company_name": "ABC Software",
    "dataset": {
      "payroll_records": [],
      "expenses": [],
      "company_name": "ABC Software",
      "industry": "Software"
    }
  }'
```

Fetch job results:

```bash
curl http://localhost:3000/job/<job_id>
```

Frontend flow:

1. Open `http://127.0.0.1:3001`
2. Upload `payroll.csv` and `expenses.csv`
3. Submit the job
4. Watch live status and results on the same page

## Project structure

```text
src/
  api/
  ai/
  db/
  jobs/
  ingestion/
  output/
  server.rs
  main.rs
```
