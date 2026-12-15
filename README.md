# soundcheck

**Test your site's schema markup, SEO and metadata on localhost, before you go live.**

Google's Rich Results Test only works on public URLs, so you usually have to publish a page just to find out its structured data is broken. soundcheck runs those checks locally: point it at `localhost` and fix problems before the audience arrives.

> ⚠️ Early development. Things will change and break.

## What it checks

- **Schema markup (JSON-LD):** syntax errors, unknown types and properties, missing required and recommended fields for Google rich results (Product, Article, Breadcrumb, Event and more)
- **Metadata:** title, meta description, canonical, robots / `noindex`, Open Graph
- **Common mistakes:** invalid dates and prices, relative URLs, and links that still point to `localhost`

Planned: accessibility checks, JavaScript-rendered pages, site crawling.

## Usage

```sh
soundcheck http://localhost:3000
soundcheck http://localhost:3000/products/shoe --json
soundcheck ./dist/index.html
```

soundcheck exits with code `1` when it finds errors, so you can use it in CI or a pre-commit hook.

## Install

```sh
git clone https://github.com/<you>/soundcheck
cd soundcheck
cargo install --path .
```

## Contributing

Issues and pull requests are welcome, especially new rules and checks.

## License

MIT
