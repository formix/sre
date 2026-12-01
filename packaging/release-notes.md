Solar Realms Elite for Linux: a remake, in Rust, of the 1995 BBS door game
by Amit Patel. One static program that runs on any Linux (x86_64 or
aarch64), with nothing else to install.

## Install

**Debian, Ubuntu and derivatives:** download the `.deb` for your machine
(`amd64` for most PCs, `arm64` for ARM), then:

```
sudo apt install ./sre_*_amd64.deb
sudo sre reset        # create a galaxy
sre                   # play it, as your Linux login
```

**Any other Linux:** download the `.tar.gz` for your machine, then:

```
tar xzf sre-*-x86_64-linux.tar.gz
cd sre-*-x86_64-linux
sudo ./install.sh     # for every user of the machine (or ./install.sh --user for yourself)
```

`SHA256SUMS` lists the files' checksums (`sha256sum -c SHA256SUMS --ignore-missing`).
The [README](https://github.com/formix/sre#readme) has the details, and how
to help by testing the game on a machine with several users.
