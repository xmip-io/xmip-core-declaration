# xmip-core-declaration

Every technology's declaration, gathered for the surfaces: the names,
settings, kinds and words a Location of each is configured with, and none
of their code (ADR-0064, amendments 2026-10-22 and 2026-11-26; open
problem 48).

The owner, 2026-10-22: the runtime library the surfaces load — VS Code's
language server, the desktop and the command line — carries every
technology's declaration, so every Location's settings are suggested and
checked on every surface. Each declaration is a `const` in its technology's
crate, in its `declaration` module beside its code, and the crate's
`declaration` feature builds it alone, its code and what that is built on
behind the default feature. A
platform service depends on no technology (`architecture.toml`), so the
runtime cannot gather them; this crate does, and holds nothing of its own
but the list.

| Item | What it is |
| --- | --- |
| `Transport` | A transport technology's declaration: its `settings` and the `schemes` a Location's address chooses it by, the technology's own `declaration::SETTINGS` and `SCHEMES` |
| `TRANSPORTS` | Every transport technology gathered, by module name |

[xmip-core-operate](https://github.com/xmip-io/xmip-core-operate), the
library the surfaces load, links this crate in its node build and carries
each declaration into the runtime's catalogue once in the process
(`operate::catalogue::carried`), before `xmip_validate_v1` or
`xmip_start_v1` reads it and `xmip_technology_catalogue_v1` answers it. So
the language server offers a file Send Location's `name` and an `aws-s3://`
Location's `access_key_id` though no node in its process loaded either
technology, and a Location's settings are held to its technology's
declaration wherever the library validates it.

**Gathered**: every transport, 86 of them, each a dependency without its
default and with its `declaration`, one `transport!(…)` line in
`TRANSPORTS`. The vendor crates
[aws](https://github.com/xmip-io/xmip-core-transport-aws) and
[azure](https://github.com/xmip-io/xmip-core-transport-azure) come
with the transports whose declarations take a setting from them, aws-s3's
`access_key_id` and azure-event-hubs' `key_name` among them, and are not
listed themselves. The 20 contracts have their `declaration` feature too
and are not listed: a surface is to find a contract by its library on the
path, through the C ABI, never by a list (ADR-0025, amendment 2026-12-06;
open problem 217).

`test/Declaration.Test.ps1` in the estate holds what this crate builds: each
technology built with its declaration alone compiles nothing beyond its
capability's own build and other technologies' declarations, and this crate
gathers every transport that declares one and builds nothing more.
