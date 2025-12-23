# Licensing Guide

## OpenCore Model

SpaceBar uses the **OpenCore licensing model**, which balances open-source principles with sustainable development.

### Two Tiers

#### 1. Source Code (GPL 3.0) - FREE ✅

**What you get:**
- Full access to all source code
- Freedom to fork, modify, and distribute
- Build the application yourself from source
- Use for personal or commercial purposes

**Requirements:**
- Any derivative works must also be GPL 3.0
- You must make your modifications available under GPL 3.0 if you distribute them

**How to build from source:**
```bash
git clone https://github.com/Zendevve/SpaceBar.git
cd spacebar
npm install
npm run tauri build
```

#### 2. Pre-Built Binaries - PAID 💰

**What you get:**
- Ready-to-use `.exe` installers (no build required)
- Automatic updates via built-in updater
- Early access to new features
- Priority support from maintainers
- Sponsor badge and recognition

**How to get pre-built binaries:**
- GitHub Sponsors: $5/month or $50/year
- One-time purchase: $20 (lifetime access)
- Enterprise licenses available

---

## Why OpenCore?

### Sustainability
Open-source projects need funding to remain maintained. OpenCore allows:
- Full-time development instead of hobby-only
- Faster bug fixes and feature releases
- Professional documentation and support
- Long-term project viability

### Freedom
Unlike proprietary software:
- Source code is **always** available (GPL 3.0)
- No vendor lock-in
- Community can fork if project is abandoned
- Technical users can audit and build themselves

### Fairness
Different users have different needs:
- **Technical users**: Build from source (free)
- **Non-technical users**: Pay for convenience (pre-built)
- **Companies**: Support the tools they depend on

---

## Frequently Asked Questions

### Can I use SpaceBar commercially?

**Yes!** Whether you build from source (free) or purchase pre-built binaries (paid), you can use SpaceBar for commercial purposes.

### Can I distribute my own builds?

**Yes**, but they must be under GPL 3.0. You cannot:
- Sell your builds as proprietary software
- Remove the GPL 3.0 license
- Claim the builds are "official" OpenBerry releases

You can:
- Build and share for free within your organization
- Create custom forks with your modifications (GPL 3.0)
- Charge for support, training, or services around SpaceBar

### What if I modify the code?

If you distribute your modified version (even as a binary), you must:
1. Make your source code available under GPL 3.0
2. Clearly mark it as a modified version
3. Not use the "SpaceBar" name/logo without permission (trademark)

Internal use (within your company) doesn't count as distribution.

### Can I get pre-built binaries for free?

No, official pre-built binaries require sponsorship or purchase. However:
- You can build from source for free
- Community members may share unofficial builds (at their own discretion)
- We may offer free beta builds during development

### What about CI/CD builds?

Automated builds from your own CI/CD pipeline are fine. The OpenCore model only applies to **official** pre-built releases distributed by the SpaceBar project.

### Is this really GPL 3.0 compliant?

**Yes!** The GPL 3.0 covers the source code and distribution. We're not restricting access to the source or preventing you from building it yourself. We're simply offering a paid convenience service (pre-built binaries) on top of the free source code.

This is similar to:
- Red Hat Enterprise Linux (source is free, support is paid)
- GitLab (source is free, hosted service is paid)
- Ardour (source is free, binaries are paid)

---

## Comparison with Other Licenses

| License | Source Access | Build Yourself | Pre-Built Binaries | Modifications | Commercial Use |
|---------|---------------|----------------|-------------------|---------------|----------------|
| **SpaceBar (GPL 3.0 OpenCore)** | ✅ Free | ✅ Free | 💰 Paid | ✅ Yes (GPL 3.0) | ✅ Yes |
| MIT/Apache | ✅ Free | ✅ Free | ✅ Free | ✅ Yes (any license) | ✅ Yes |
| Proprietary | ❌ No | ❌ No | 💰 Paid | ❌ No | ⚠️ License-dependent |
| GPL 3.0 (standard) | ✅ Free | ✅ Free | ✅ Free | ✅ Yes (GPL 3.0) | ✅ Yes |

---

## Support the Project

### Why Sponsor?

- ⚡ **Get convenience**: Pre-built binaries without compiling
- 🚀 **Early access**: New features before public release
- 💬 **Priority support**: Faster responses to issues
- 🏆 **Recognition**: Sponsor badge on GitHub
- ❤️ **Give back**: Help sustain open-source development

### Sponsorship Tiers

**Individual**: $5/month
- Pre-built binaries
- Automatic updates
- Sponsor badge

**Professional**: $25/month
- Everything in Individual
- Priority bug fixes
- Email support

**Enterprise**: Contact us
- Everything in Professional
- Custom SLA
- Private support channel
- Volume licensing

[Become a Sponsor](https://github.com/sponsors/yourusername)

---

## Legal

This licensing guide is for informational purposes. The full legal terms are in the [LICENSE](LICENSE) file. For legal questions, consult a lawyer.

**TLDR**: Source code is GPL 3.0 (free). Official pre-built binaries require payment. You can always build from source yourself for free.
