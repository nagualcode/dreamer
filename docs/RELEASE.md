*A drum computer with its lid off.*

![The panel](https://github.com/@REPO@/raw/@TAG@/docs/panel.png)

Sixteen keys, twenty-eight kits and eighteen presets from six towns of the eighties: Detroit, the warehouses, Minneapolis, Memphis, Kingston, and New York when hip-hop was new. Every hit is worked out while it rings. No samples inside, no latency, next to no work for the processor.

| You have | Take | Then |
|---|---|---|
| a Mac with Apple Silicon, macOS 11 or later | `D-Town-macOS-arm64-@TAG@.zip` | unzip it and run `./install.sh` in a terminal. The plug-ins carry no Apple certificate; the installer tells macOS that you asked for them |
| Windows 10 or 11 | `D-Town-Windows-x86_64-@TAG@.zip` | `D-Town.vst3` goes to `C:\Program Files\Common Files\VST3`; `D-Town.clap` and the folder `D-Town.presets` go to `C:\Program Files\Common Files\CLAP` |
| Linux on x86_64, not older than Ubuntu 22.04 or Debian 12 | `D-Town-Linux-x86_64-@TAG@.tar.gz` | unpack it and run `./install.sh` |

AU, VST3 and CLAP on the Mac, VST3 and CLAP elsewhere, and a standalone everywhere. `MANUAL.md` in the package has the rest.

Before it was published, this build passed `auval -strict`, `pluginval` at strictness 10 on all three systems, `clap-validator`, and its own tests. If your host still finds a way to upset it, open an issue and say which host.
