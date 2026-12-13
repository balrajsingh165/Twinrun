# Security policy

Twinrun processes production data from systems of record and produces evidence that regulators rely on. Security defects are treated as the most serious class of defect.

## Supported versions

Twinrun is pre-release. There are no released versions and nothing is supported for production use. Fixes are made on `main` only. This table will list supported versions from the first release.

| Version | Supported |
| --- | --- |
| Unreleased `main` | Fixes only on `main` |

## Reporting a vulnerability

**Do not open a public issue, pull request or discussion for a security problem.**

Report privately through GitHub: on the repository page, open the **Security** tab and choose **Report a vulnerability**. This creates a private advisory visible only to the maintainers.

If that option is not shown, private reporting has not been enabled yet (tracked as T-015 in [`todo.md`](../todo.md)). In that case open a public issue that says only "I have a security report; please provide a private channel", with no details.

Include, as far as you can:

- The component and version or commit.
- What an attacker can do, and what they need in order to do it.
- Steps to reproduce, with a minimal synthetic input.
- Whether the problem is already public.

**Never include real production data, customer identifiers, credentials or keys in a report.** Reproduce with synthetic data. If a report can only be demonstrated on real data, describe it and we will work out a safe way to proceed.

## What to expect

These are targets. They become commitments when a security contact is named (T-016).

| Stage | Target |
| --- | --- |
| Acknowledgement | Within 3 working days |
| Initial assessment and severity | Within 10 working days |
| Fix or mitigation for critical and high severity | Within 30 days of confirmation |
| Fix for medium and low severity | In the next planned release |
| Public advisory | When a fix is available, coordinated with the reporter |

We will credit reporters who want credit, and will not pursue good-faith research that follows this policy, avoids privacy violations and service disruption, and gives us reasonable time to fix before disclosure.

## Scope

In scope:

- Code in this repository: decoders, parsers, comparison, rules, evidence, tools and CI configuration.
- Defects that could cause a wrong verdict: a real difference reported as equal, or a tampered record accepted as valid. These are security defects here, even when no data is exposed.
- Exposure of recorded data, keys or secrets.
- Supply-chain weaknesses in the build, dependencies or generated code.

Out of scope:

- Vulnerabilities in a customer's own systems or infrastructure.
- Findings that need physical access or an already compromised administrator account.
- Reports from automated scanners with no demonstrated impact.

## Severity

| Severity | Examples |
| --- | --- |
| Critical | A real behavioural difference can be made to pass. A signed record or the audit log can be altered without detection. Recorded data leaves the customer's network. Code execution from a crafted input file |
| High | Masked data can be unmasked without the customer's key service. One project can read another's data. A crafted file crashes or hangs a run |
| Medium | Field values reach logs or error output. A rule can be applied without its required approval |
| Low | Hardening gaps with no direct path to the above |

## More

- [Security overview and control matrix](security/README.md)
- [Threat model](security/threat-model.md)
- [Secure development lifecycle](security/secure-development.md)
- [Data handling](security/data-handling.md)
