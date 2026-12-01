---
name: docs-for-ai
description: "Use when making documentation usable by AI agents and LLMs — writing an llms.txt file (and llms-full.txt), serving markdown versions of pages (.md URLs, Accept: text/markdown), writing AGENTS.md for coding agents, and structuring docs so retrieval returns self-contained, correct chunks with runnable code."
license: MIT
---

# Docs for AI Agents

Makes the agent publish documentation that LLMs and coding agents can find, fetch cheaply and
quote correctly: an `llms.txt` index, clean markdown for every page, an `AGENTS.md` for the
repo, and pages written so any section still makes sense when retrieved on its own.

## When to Use This Skill
- Adding `/llms.txt` (and optionally `/llms-full.txt`) to a docs site or product site
- Serving a markdown version of each docs page for agents
- Writing or trimming `AGENTS.md` so coding agents build, test and follow conventions correctly
- Restructuring docs that chatbots, RAG pipelines or coding agents keep misquoting
- Reviewing docs for content that is invisible to agents (images, tabs, client-rendered text)

Human-facing structure and style: `technical-writing`, `docs-site`, `readme-writing`.
Retrieval pipelines on your side: `rag-patterns`. Search rankings: `seo-optimization`.

## llms.txt Format (llmstxt.org)
Served at `/llms.txt` (or a subpath such as `/docs/llms.txt`, covering URLs below it). Sections
in this order; only the H1 is required:
1. `# Project name`
2. `> One-paragraph summary` (blockquote) — what it is, who it is for
3. Optional prose or bullet lists (no headings) — key facts an agent must not get wrong
4. `## Section` file lists: `- [Name](url): optional note`
5. `## Optional` — links an agent may skip when context is short

```markdown
# Acme Queue

> Acme Queue is a hosted job queue with an HTTP API and SDKs for TypeScript and Python.
> Current major version: v4. All examples assume v4.

- Authenticate with `Authorization: Bearer $ACME_API_KEY`; keys are per project.
- Jobs are at-least-once; make handlers idempotent.

## Docs
- [Quickstart](https://acme.dev/docs/quickstart.md): install, first job, first worker
- [API reference](https://acme.dev/docs/api.md): every endpoint with request/response schemas
- [Retries and failures](https://acme.dev/docs/retries.md): backoff, dead-letter queues

## Examples
- [Next.js worker](https://acme.dev/docs/examples/nextjs.md)

## Optional
- [Changelog](https://acme.dev/changelog.md)
- [Migrating from v3](https://acme.dev/docs/migrate-v3.md)
```
Link to the `.md` versions, not HTML. Notes after `:` should say what the page answers, so an
agent can choose without fetching. `llms-full.txt` (all docs concatenated) is a widely used
convention from docs platforms, not part of the spec; provide it for small/medium docs only.

## Markdown Versions of Pages
- Per the spec, `page.html` → `page.html.md` (or `page.md`); directory URLs → `index.html.md`/`index.md`.
- Advertise them: `<link rel="alternate" type="text/markdown" href="/docs/quickstart.md">`.
- Some agents send `Accept: text/markdown`; content negotiation on that header is a community
  convention (no formal standard) — support it in addition to `.md` URLs, never instead.
```ts
// Fetch-style handler (Workers, Bun, Deno, Hono): same URL, markdown for agents
export async function handle(req: Request, render: (path: string, md: boolean) => Promise<string>) {
  const url = new URL(req.url);
  const wantsMd = url.pathname.endsWith('.md') || (req.headers.get('accept') ?? '').includes('text/markdown');
  const path = url.pathname.replace(/\.md$/, '');
  return new Response(await render(path, wantsMd), {
    headers: {
      'content-type': wantsMd ? 'text/markdown; charset=utf-8' : 'text/html; charset=utf-8',
      vary: 'Accept',                      // stop caches serving markdown to browsers
    },
  });
}
```
Generate the markdown from the same source as the HTML at build time (MDX → strip components
to plain markdown). Expand tabs and include-snippets inline; drop navigation, cookie banners and
footers.

## AGENTS.md for Repositories
Plain markdown at the repo root, read by many coding agents (opencode, Codex, Cursor, Copilot's
agent, Gemini CLI and others); the closest `AGENTS.md` to the edited file wins, and the user's
prompt overrides it. In opencode, `/init` drafts one, and `opencode.json` `"instructions"` can
pull in more files (`["CONTRIBUTING.md", "packages/*/AGENTS.md"]`).
```markdown
# AGENTS.md
## Setup
- Node 22, pnpm 10. Install: `pnpm install`. Dev server: `pnpm dev` (port 3000).
## Checks (run before finishing)
- `pnpm typecheck && pnpm lint && pnpm test`
- Single test: `pnpm vitest run path/to/file.test.ts`
## Conventions
- Server code lives in `src/server/`; never import it from `src/components/`.
- Database changes go through `pnpm db:migrate:new <name>`; never edit applied migrations.
## Don't
- Don't commit `.env*`; don't bump dependencies unless the task asks.
```
Keep it short (commands, boundaries, gotchas). Put what humans need in README; what an agent
gets wrong goes in AGENTS.md. Every command in it must run as written.

## Writing Pages That Retrieve Well
- One topic per page; one question per section; descriptive headings ("Retry a failed job",
  not "Overview").
- Make every section self-contained: name the product and version, never "as above".
- Code blocks complete: imports, install command, env var names, expected output.
- State versions and defaults explicitly; mark deprecated APIs with the replacement inline.
- Put facts in text, not only in images, diagrams, tabs or tooltips.
- Use tables for parameters (name, type, default, description).

## Rules
- Follow the llms.txt section order; only H1 is required; link to markdown, not HTML.
- Generate llms.txt and markdown from the docs source in the build — never hand-maintain a copy.
- Send `Vary: Accept` whenever the response depends on `Accept`.
- Keep AGENTS.md under version control, terse, and verified by running each command.
- Never put secrets, internal URLs or customer data in llms.txt, markdown exports or AGENTS.md.
- Do not claim llms.txt improves search ranking or that a given crawler uses it.

## Common Mistakes
- **llms.txt listing every page with no notes**: an agent cannot choose; add one-line notes and
  move the long tail to `## Optional`.
- **Markdown export still full of JSX/HTML** (`<Tabs>`, `<Callout>`): flatten to plain markdown.
- **Stale llms.txt** after a docs reorg: 404 links; generate it and link-check in CI.
- **AGENTS.md as a style essay**: agents need commands and hard boundaries, not philosophy.
- **Conflicting nested AGENTS.md files**: root says pnpm, package says npm — keep them consistent.

## Verify
- `curl -s https://site/llms.txt | head -20` — H1 first, blockquote second, links resolve.
- Link-check every URL in llms.txt; all must return 200:
  `curl -s https://site/llms.txt | grep -oE 'https?://[^)]+' | xargs -n1 curl -s -o /dev/null -w '%{http_code} %{url_effective}\n'`
- `curl -sI -H 'Accept: text/markdown' https://site/docs/quickstart` → `content-type: text/markdown`, `vary: Accept`.
- `curl -s https://site/docs/quickstart.md` has no HTML tags or MDX components.
- Ask an agent a question using only llms.txt plus one page; it answers with the right version.
- Run every AGENTS.md command in a clean checkout; all succeed.
