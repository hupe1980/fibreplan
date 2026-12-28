# Security policy

fibreplan reads files from elsewhere, and network plans are confidential. These are bugs:

- a panic, an endless loop, or memory out of proportion to the file, in the library, the command line or the Python package;
- anything that lets the checker page send a plan, or part of it, anywhere, or run text from a plan as code.

Please report vulnerabilities privately through
[GitHub security advisories](https://github.com/hupe1980/fibreplan/security/advisories/new). A check that is wrong
or missing is best reported as a public issue that cites the GIS-Nebenbestimmungen; please do not attach real plans or
their reports, which carry ids and positions.

Until 1.0, only the latest release receives fixes.
