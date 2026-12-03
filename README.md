# Laravel for Rust on Heaven

A [Laravel for Rust](https://laravel.com/rust) app that deploys to a
[Heaven](https://heaven.dev) Computer with `git push`. The web server, a queue
worker, the scheduler and Postgres all run on one Computer, a Linux VM with
root.

The app is the starter from `laravel new` plus a small site checker: enter an
HTTPS address, a queued job fetches it, and the page shows the status code and
response time. A daily scheduled task deletes checks older than a week. The
first commit is the unchanged starter, so `git diff HEAD~1 --stat` lists
everything this example adds.

## Deploy it

You need a Heaven account with a pool that has room for a Computer, and the
`heaven` CLI or the dashboard.

1. **Make a Computer.**

   ```sh
   heaven create my-app --wait
   ```

2. **Set it up.** This installs Rust, Node.js (if the image's is too old) and
   Postgres, makes the database and writes the app's settings to `~/app.env`
   on the Computer. It took 24 seconds on a new Computer.

   ```sh
   ssh my-app@heaven.dev 'bash -s' < bin/heaven-setup
   ```

3. **Push.** The first push compiles every dependency, and went live after
   6 minutes on 2 vCPUs. Later pushes reuse the compiled dependencies and
   rebuild only the app's own code: a code change went live in 16 seconds.

   ```sh
   git push my-app@heaven.dev:app main
   ```

4. **Open it** at `https://my-app.heaven.dev`. The site is private: only you,
   and people you share the Computer with, can open it, after signing in to
   Heaven.

The site checker fetches any HTTPS address a visitor types in. Keep the site
private, or take the checker out, before you open the site to everyone.

## Preview a branch

Copy the Computer, then push the branch to the copy:

```sh
heaven create my-app-my-branch --copy my-app
git push my-app-my-branch@heaven.dev:app my-branch:main
```

The copy was ready in 3 seconds, and the branch went live at
`https://my-app-my-branch.heaven.dev` 21 seconds later. A copy starts with
everything on the original's disk: Rust, Cargo's compiled dependencies,
Postgres and its data, and `~/app.env`, so treat it like the original. It's
private to you, since shares stay with the original, and its worker and
scheduler use its own copy of the database. Delete it when you're done:

```sh
heaven delete my-app-my-branch
```

## How it runs on Heaven

Heaven's [git push deploys](https://heaven.dev/docs/deploys) build each commit
in its own directory, start it beside the live version, check it and then
switch visitors to it. This example adds five things for that:

- **`Procfile`**: `web: bin/heaven-web`. Heaven keeps only the `web:` line
  running (any other line is a one-off job you run by name), so
  [`bin/heaven-web`](bin/heaven-web) starts the server, `queue:work` and
  `schedule:work` together. If one of them stops, it stops the other two and
  exits, and Heaven starts all three again.
- **`heaven.json`**: runs [`bin/heaven-build`](bin/heaven-build)
  (`npm ci`, `npm run build`, `cargo build --release --locked`) with a
  40-minute limit, checks `/up` and gives old requests 20 seconds to finish.
- **Files that outlive a deploy.** Each commit's directory is deleted two
  deploys later, so `bin/heaven-web` points `storage/` at `$HEAVEN_DATA_DIR`,
  which Heaven keeps. Settings live in `~/app.env`, outside the repository.
  `APP_URL` defaults to the Computer's own address; set it there for a
  custom domain. The starter's `.cargo/config.toml` already keeps Cargo's
  build directory in `~/.cargo`, which is why a push recompiles only the
  app's own code.
- **HTTPS links.** Heaven's HTTPS proxy reaches the app from `127.0.0.1`, so
  [`src/app.rs`](src/app.rs) trusts loopback as a proxy. Without it the app
  sees plain HTTP, builds `http://` redirects, and browsers refuse to follow
  them after a form post. Heaven's docs cover this under
  [HTTP and TLS](https://heaven.dev/docs/websites#http-and-tls).
- **Two versions at once.** For up to 20 seconds of each deploy the old and
  new versions both run. Two queue workers share the database queue safely,
  and the scheduled task uses `on_one_runner`, so it runs once even if it's
  due in that minute. Each version runs `migrate --force` before it serves, so
  write migrations the old version can live with.

## What it measured

On a new Computer in a pool of one Heaven Tiny block (2 shared vCPUs,
8 GiB of RAM), December 3, 2026, laravel-rust 0.1.5:

| | |
| --- | --- |
| Setup script | 24 s |
| First push, until live | 6 min 13 s (frontend 7 s, binary 6 min 5 s) |
| Push of a change to the app's code, until live | 16 s (frontend 5 s, binary 9 s) |
| Branch preview: copy the Computer, then push | Copy 3 s, then live 21 s later |
| Release binary | 58 MB |
| Cargo build directory | 1.3 GB, plus 361 MB of downloaded crates |
| Memory in use on the Computer at the first build's peak | About 1.7 GB |
| Memory while idle | Server 29 MB, worker 32 MB, scheduler 28 MB, Postgres about 110 MB |

## Limits

- **One Computer in one region.** Heaven runs in Montreal, Canada (US East).
  Nothing scales out by itself: for more room, grow the pool.
- **Postgres is yours to run.** Heaven backs up the Computer's disk off-site
  every hour, but a disk copy isn't a database backup. If the data matters,
  run `pg_dump` on a schedule too.
- **The build runs on the Computer**, in the same CPU and memory as the live
  app.
- **Broadcasting** uses the `log` driver. Laravel for Rust's docs say its
  `reverb:start` server is for local development.

## Run it on your own machine

It's a standard Laravel for Rust app: see the
[installation guide](https://laravel.com/rust/docs/installation). `cargo test`
needs Postgres at the `DATABASE_URL` in `.env`.

## License

MIT, as the Laravel starter: see [LICENSE.md](LICENSE.md).
