# Security Policy

## Reporting a Vulnerability

If you discover a security vulnerability in Resonix, please **DO NOT** open a public GitHub issue. Instead, please report it privately.

### How to Report

1. **Email**: Send a detailed report to security@resonix.dev (if available)
2. **Alternative**: Create a private security advisory on GitHub:
   - Go to the repository
   - Click "Security" tab
   - Select "Report a vulnerability"

### What to Include

- Description of the vulnerability
- Affected versions
- Steps to reproduce (if applicable)
- Potential impact
- Suggested fix (if you have one)

## Response Timeline

We aim to:
- **Acknowledge** your report within 48 hours
- **Provide initial assessment** within 5 days
- **Release a fix** within 30 days for critical issues
- **Credit you** in the patch release (if desired)

## Scope

This security policy applies to:
- The main Resonix binary and core libraries
- Official releases (tagged on GitHub)

Out of scope:
- Undisclosed alpha/beta features
- Security misconfigurations by users
- Issues in user's own forks

## Security Best Practices for Users

### Library Database
- Resonix stores metadata in `~/.local/share/resonix/library.db`
- Restrict permissions to your user only: `chmod 700 ~/.local/share/resonix/`

### Configuration File
- `~/.config/resonix/config.toml` may contain paths to sensitive directories
- Use standard Unix file permissions

### Audio Files
- Resonix only reads audio files; it doesn't modify them
- Ensure your music directory has appropriate access controls

## Disclosure Policy

Once a fix is released:
1. We will publish a security advisory
2. Provide a patch version release
3. Credit the reporter (unless anonymity is requested)

## Patches

- Security patches will be released as patch versions (e.g., 0.1.1)
- Minimal changelogs for security releases to avoid revealing details
- All users strongly encouraged to update immediately
