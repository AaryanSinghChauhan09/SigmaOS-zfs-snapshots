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

- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — SigmaOS package build system
- [SigmaOS-ports](https://github.com/AaryanSinghChauhan09/SigmaOS-ports) — SigmaOS ports tree
- [SigmaOS-dkms](https://github.com/AaryanSinghChauhan09/SigmaOS-dkms) — SigmaOS dynamic kernel module support
- [SigmaOS-zfs-integration](https://github.com/AaryanSinghChauhan09/SigmaOS-zfs-integration) — SigmaOS ZFS dataset engine
- [SigmaOS-rollback](https://github.com/AaryanSinghChauhan09/SigmaOS-rollback) — SigmaOS transactional rollback manager & records
- [SigmaOS-pkg-solver](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-solver) — SigmaOS dependency solver
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — SigmaOS rolling-release update manager
- [SigmaOS-atomic-root](https://github.com/AaryanSinghChauhan09/SigmaOS-atomic-root) — SigmaOS atomic root updates
- [SigmaOS-efi-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-efi-boot) — SigmaOS EFI boot integration
- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — SigmaOS snapshot & recovery utility
