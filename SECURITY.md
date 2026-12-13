# Security

Please report security problems privately to **koolhippollc@gmail.com** with
the subject "Masukaba security". We aim to reply within 7 days. Please do not
open a public issue for a vulnerability.

Design notes:
- No network access, no server, no accounts.
- Inputs (text, logo images, saved library) are size-limited and parsed with
  memory-safe code; a damaged library file is set aside instead of crashing.
- Release builds are produced and signed by KoolHippo LLC only.
