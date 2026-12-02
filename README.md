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
Hello World. Run `cargo test` to test the application.

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

If you discover a security vulnerability within Laravel, please send an e-mail to Taylor Otwell via [taylor@laravel.com](mailto:taylor@laravel.com). All security vulnerabilities will be promptly addressed.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).
