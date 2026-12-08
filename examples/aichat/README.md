# aichat: read the route's own facts into per-model token limits

- Upstream: `sigoden/aichat`, client configuration per config.example.yaml
  (`clients:` entries of type `openai-compatible` declare per-model
  `max_input_tokens` by hand today).
- Deliverables: `client/check.ts` (reference client, bun/node, no dependencies)
  and `server/` (a listing item whose `describedby` carries a model-layer
  facts document inline, contract H4 — the spec repo's OpenAI example listing
  reused as the fixture).
- Integration point: filling a `models:` entry for an OpenAI-compatible
  client — facts `limit.context` maps to `max_input_tokens`, under explicit
  config overrides (contract C4).
- Behavior: decode `describedby` data, verify size and sha256 over the exact
  bytes, read limits type-checked; any failure is a warning and behavior is
  unchanged (C1-C5).
- Verification: `bun client/check.ts server/listing.json gpt-6.1-sol` prints
  `{"model":"gpt-6.1-sol","layer":"model","context":1050000,"output":128000}`
  with digest and size verified. Not wired into an aichat checkout; the
  checker is the contract logic the config path would call.
