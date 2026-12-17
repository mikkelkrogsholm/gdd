# Reporting a security concern

If you suspect a vulnerability, keep sensitive details private. Check the
[Security tab](https://github.com/mikkelkrogsholm/gdd/security) for a private
reporting option. If it is unavailable, contact the
[maintainer](https://github.com/mikkelkrogsholm) privately or open an issue
requesting a private contact channel. Omit vulnerability details from a
public request.

In the private report, include the GDD tag or commit, operating system,
affected command or API, impact and a minimal example using invented data.
Remove tokens, customer models, private source, local paths and raw logs that
might contain secrets.

## Working with untrusted projects

- Treat model text, pseudocode, imported observations and recorded command
  labels as data. The trusted host decides what may run and where.
- Review external tools and project scripts before execution. Use an isolated
  checkout and limit the credentials available to a check.
- Keep the evidence policy independent of the change under review. Check
  revisions and assumptions before relying on a receipt.
- Compare downloaded files with the release checksums. A matching checksum
  identifies bytes. Verify the origin separately.

See [host responsibilities](HOST.md) and [version policy](RELEASING.md).
