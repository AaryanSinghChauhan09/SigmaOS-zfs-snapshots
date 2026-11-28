# SigmaOS-zfs-snapshots

SigmaOS component: **zfs-snapshots** — ZFS-style dataset snapshots. Datasets hold named snapshots; policies schedule creation (hourly/daily/weekly) and retention (keep N newest). Snapshots are immutable point-in-time records; rollback clones dataset state from a snapshot. Policy/bookkeeping layer — CoW block ops are delegated to sigmaos-zfs-integration.

## Structure

- `src/lib.rs` — library implementation
- `src/main.rs` — CLI entry point
- `docs/` — architecture, principles, testing, security docs

## License

GPL-3.0-or-later
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-zfs-snapshots) - Full Wiki documentation for all SigmaOS components

## See Also

Related SigmaOS **Package Management** repositories:

- [SigmaOS-build-system](../SigmaOS-build-system/README.md) — SigmaOS package build system
- [SigmaOS-ports](../SigmaOS-ports/README.md) — SigmaOS ports tree
- [SigmaOS-dkms](../SigmaOS-dkms/README.md) — SigmaOS dynamic kernel module support
- [SigmaOS-zfs-integration](../SigmaOS-zfs-integration/README.md) — SigmaOS ZFS dataset engine
- [SigmaOS-rollback](../SigmaOS-rollback/README.md) — SigmaOS transactional rollback manager & records
- [SigmaOS-pkg-solver](../SigmaOS-pkg-solver/README.md) — SigmaOS dependency solver
- [SigmaOS-update-system](../SigmaOS-update-system/README.md) — SigmaOS rolling-release update manager
- [SigmaOS-atomic-root](../SigmaOS-atomic-root/README.md) — SigmaOS atomic root updates
- [SigmaOS-efi-boot](../SigmaOS-efi-boot/README.md) — SigmaOS EFI boot integration
- [SigmaOS-recovery-system](../SigmaOS-recovery-system/README.md) — SigmaOS snapshot & recovery utility
