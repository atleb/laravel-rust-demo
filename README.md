# Laravel Rust demo

A demo based on the official Laravel Rust starter. It retains the starter's
Inertia/React welcome page and adds the [documented Hello World route](https://laravel.com/rust/docs/routing#basic-routing)
at `/greeting`. Laravel Rust is currently in beta.

## Getting started

Install Rust 1.99 or later, Node.js, and the [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli).
Then, from this directory:

```sh
npm ci
laravel key:generate
laravel migrate
laravel dev
```

`key:generate` creates `.env` from `.env.example` if it is missing. Keep
`.env` private: it contains the application encryption key. The demo uses a
local SQLite database, created in `storage/app` by the migration command.

Visit [http://127.0.0.1:8000](http://127.0.0.1:8000) for the welcome page
or [http://127.0.0.1:8000/greeting](http://127.0.0.1:8000/greeting) for
Hello World.

if not normally or globally doing Laravel, then need to set path also:

```sh
export PATH="$HOME/.cargo/bin:$HOME/.laravel/bin:$PATH"
laravel dev
```

Run `cargo test` to test the application.

## About Laravel

see [Laravel-info.md](/Laravel-info.md)
