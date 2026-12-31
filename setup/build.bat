@echo off
rem Builds OrganDonor-Setup.exe into target\release, without the paths of this PC in it.
rem (x86-64-v3: AVX2, which the game itself needs)
setlocal
cd /d "%~dp0"
set "RUSTFLAGS=-C target-cpu=x86-64-v3 --remap-path-prefix=%USERPROFILE%=home --remap-path-prefix=%CD%=setup"
cargo build --release --bin OrganDonor-Setup --bin mkrecipe --bin badges
