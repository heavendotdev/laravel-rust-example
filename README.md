# Test Laravel for Rust in a Heaven sandbox

This example checks an HTTPS address in a queued job and shows its status code and response time. [Heaven](https://heaven.dev) provides fast, reliable, and cheap sandboxes for coding agents. Use a disposable Linux VM to check a change before deploying it.

## Test the frontend in a sandbox

Install the [Heaven CLI](https://heaven.dev/docs/getting-started) and sign in. Choose a funded project with room for a 15-minute [run](https://heaven.dev/docs/spending). In this repository, make a clean archive of the commit to test. Review the tracked files before uploading.

```sh
tmpdir=$(mktemp -d)
git archive --format=tar HEAD > "$tmpdir/app.tar"
hvn sandbox create laravel-check --seconds 900
```

Once the sandbox is running, exit the interactive shell if it opened. From the same local terminal, upload the archive to the **new** sandbox. If the name is already taken, choose a different one before continuing.

```sh
hvn sandbox upload laravel-check /work/app.tar "$tmpdir/app.tar"
hvn sandbox exec laravel-check -- 'cd /work && tar -xf app.tar && node --version && npm --version'
```

The [CI workflow](.github/workflows/) uses Node.js 24. Install that version in the sandbox if needed. Run the same frontend checks as CI.

```sh
hvn sandbox exec laravel-check -- 'cd /work && npm ci && npm run types:check && npm run check && npm run build'
```

For the Rust suite, set up a disposable PostgreSQL database and a stable Rust toolchain in the guest. Follow the [Laravel for Rust installation guide](https://laravel.com/rust/docs/installation). Use a test `DATABASE_URL` in the guest and run `cargo test`. Keep production credentials out of the sandbox. For database durability, read the [disk mode guidance](https://heaven.dev/docs/files#disk-mode).

## Keep working on a change

The archive above contains only committed files. To keep edits you make inside the VM and resume running processes, follow the [development environment guide](https://heaven.dev/use-cases/development-environments) before stopping the sandbox.

For a UI review, start the app in the sandbox with test data and [share a private HTTPS preview](https://heaven.dev/use-cases/app-previews). The frontend build alone does not start a web server.

## Finish the run

[Download](https://heaven.dev/docs/files) any results you need. To keep the files for a later run, use `hvn sandbox stop laravel-check`. To discard the sandbox and its files permanently, check its ID first and use `hvn sandbox delete` with that ID. Closing your terminal alone leaves the sandbox running.

## Previous deployment example

The Procfile, `heaven.json` and `bin/heaven-*` files were written for the former Computer deployment service. They expect its environment and process supervisor. The sandbox workflow above runs checks without those deployment hooks. For older installations, check the [service notice](https://pools.heaven.dev/) and [export instructions](https://pools.heaven.dev/docs/snapshots#export).

## License

MIT, as the Laravel starter. See [LICENSE.md](LICENSE.md).
