---
description: Database agent - PostgreSQL management and migrations
---

# Database Agent Workflow

This workflow manages PostgreSQL database operations.

## Prerequisites

- Docker Desktop running
- PostgreSQL client tools installed

## Start Database Container

// turbo

1. Start PostgreSQL container

```bash
cd c:\Users\wavet\code\sekolah01
docker-compose -f docker/docker-compose.yml up -d postgres
```

## Run Migrations

2. Run database migrations

```bash
cd c:\Users\wavet\code\sekolah01
cargo run --bin db-migrate
```

## Seed Database

3. Seed initial data

```bash
cd c:\Users\wavet\code\sekolah01
cargo run --bin db-seed
```

## Reset Database (DESTRUCTIVE)

4. Drop and recreate database

```bash
cd c:\Users\wavet\code\sekolah01
cargo run --bin db-reset
```

## Backup Database

5. Create database backup

```bash
cd c:\Users\wavet\code\sekolah01\database\backups
docker exec sekolah01-postgres pg_dump -U postgres sekolah01 > backup_$(Get-Date -Format "yyyyMMdd_HHmmss").sql
```
