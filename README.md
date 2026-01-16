# jobs-playground

Minimal setup to demo the [job](https://crates.io/crates/job) crate - a Postgres-backed async job scheduler for Rust.

## Prerequisites

- Rust
- Docker

## Usage

```bash
# Start postgres and run the app
just start

# Or separately:
just up      # start postgres
just run     # run the app
just down    # stop postgres
```

## pgAdmin 4 Setup

To connect to the database in pgAdmin 4:

1. Right-click **Servers** → **Register** → **Server**
2. **General tab:** Name: `jobs-playground`
3. **Connection tab:**
   - Host: `localhost`
   - Port: `5432`
   - Maintenance database: `jobs_playground`
   - Username: `postgres`
   - Password: `password`
4. Click **Save**
