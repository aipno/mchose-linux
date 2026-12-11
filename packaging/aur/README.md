# AUR 发布

AUR 只接收打包文件（PKGBUILD、`.SRCINFO`、`.install`），源码由 makepkg 从
PKGBUILD 里的公开 URL 下载。因此发布前需要先把对应版本的 tag 推到 GitHub，
AUR 才能下载到源码。

当前 `mchose`、`mchose-git`、`mchose-bin` 在 AUR 上都还没有被占用。

## 1. 发布源码 tag

确认 `Cargo.toml` 的版本与 `PKGBUILD` 的 `pkgver` 一致，并把要发布的提交
推到 GitHub：

```sh
git tag -a v0.1.0 -m "mchose 0.1.0"
git push github main
git push github v0.1.0
```

`PKGBUILD` 的 source 指向
`https://github.com/aipno/mchose-linux/archive/refs/tags/v0.1.0.tar.gz`。
如果 tag 名或仓库地址改变，同步修改 `source`。

## 2. 生成校验和与 .SRCINFO

在本目录执行（`updpkgsums` 会下载 tag tarball 并写入 sha256）：

```sh
cd packaging/aur
updpkgsums
makepkg --printsrcinfo > .SRCINFO
```

每次修改 `PKGBUILD` 后都要重新生成 `.SRCINFO`，否则 AUR 页面和实际包不一致。

## 3. 配置 AUR 账户与 SSH key（只需一次）

1. 在 <https://aur.archlinux.org/register/> 注册账户。
2. 生成 SSH key 并把公钥粘贴到 AUR 账户设置的 “SSH Public Key”：

   ```sh
   ssh-keygen -t ed25519 -f ~/.ssh/aur -C "aur"
   cat ~/.ssh/aur.pub
   ```

3. 在 `~/.ssh/config` 中添加：

   ```
   Host aur.archlinux.org
     User aur
     IdentityFile ~/.ssh/aur
   ```

4. 验证：

   ```sh
   ssh aur@aur.archlinux.org help
   ```

## 4. 首次推送

AUR 仓库地址固定为 `ssh://aur@aur.archlinux.org/<pkgname>.git`。首次推送会在
AUR 上创建包（包名必须尚未被占用）：

```sh
git clone ssh://aur@aur.archlinux.org/mchose.git aur-mchose
cd aur-mchose
cp /path/to/mchose-linux/packaging/aur/PKGBUILD \
   /path/to/mchose-linux/packaging/aur/.SRCINFO \
   /path/to/mchose-linux/packaging/aur/mchose.install .
git add PKGBUILD .SRCINFO mchose.install
git commit -m "Initial import: mchose 0.1.0-1"
git push origin master
```

不要在 AUR 仓库里提交源码 tarball、构建产物或二进制。

## 5. 后续更新

1. 修改 `PKGBUILD` 的 `pkgver`（上游新版本）或 `pkgrel`（仅打包修正）。
2. 重新运行 `updpkgsums` 和 `makepkg --printsrcinfo > .SRCINFO`。
3. 把更新后的三个文件复制到 AUR clone，提交并推送。

## 可选检查

本地可以先验证包能构建和安装：

```sh
makepkg -si
namcap PKGBUILD
```
