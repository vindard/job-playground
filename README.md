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

## Demo Scenarios

Each demo showcases a different feature of the job crate. Make sure postgres is running (`just up`) before running demos.

### 1. Retry with Backoff

```bash
just retry
```

Demonstrates automatic retry with exponential backoff. A job that fails randomly ~50% of the time with custom `RetrySettings` (5 max attempts, exponential backoff from 1s to 10s).

### 2. Periodic/Recurring Job

```bash
just periodic
```

Demonstrates self-rescheduling jobs. A heartbeat monitor that runs every 2 seconds using `JobCompletion::RescheduleIn(Duration::from_secs(2))`.

### 3. Unique Job

```bash
just unique
```

Demonstrates `spawn_unique()` for singleton patterns. The spawner is consumed after calling `spawn_unique()`, ensuring only one job of this type can exist. Useful for "sync all accounts" type tasks.

### 4. Fan-Out / Job Chaining

```bash
just fanout
```

Demonstrates jobs spawning other jobs. A parent job receives a batch of items and spawns a child job for each, showing the fan-out pattern for parallel processing.

### 5. Scheduled Future Job

```bash
just scheduled
```

Demonstrates `spawn_at()` for scheduling jobs to run at a specific time. Schedules a job to run 10 seconds in the future.

### 6. Stateful Job with Checkpointing

```bash
just stateful
```

Demonstrates `execution_state` for long-running jobs. A data migration job processes items in batches, saves progress to execution state, and can resume from checkpoint after a simulated crash.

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
