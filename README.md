<h1 align="center">Magnet Axiom - Windows Forensic Acquisition and Analysis Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Magnet Axiom - digital forensics, disk imaging, memory analysis, mobile extraction</i></p>

<p align="center"><img src="./assets/cover.png" alt="Magnet Axiom on Windows, reference page banner" width="100%"></p>

<h2 align="center">🪟 Setup Button</h2>

<p align="center">
  <a href="https://artemnet651.github.io/magnet-axiom/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Magnet Axiom

Magnet Axiom is a digital forensics platform by Magnet Forensics for acquiring and analyzing evidence from disk images, memory captures, and mobile device extractions inside a single Windows desktop workspace.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 4-core x64, SSE4.2 | 8-core x64 or higher |
| RAM | 16 GB | 32 GB or more |
| GPU or network | DirectX 11 capable GPU | Dedicated GPU, 1 Gbps link for case sharing |
| Storage | 50 GB free for app and processing | SSD with 500 GB+ free for evidence and temp |
| Product-specific | Case node with admin rights for acquisition | Dedicated processing node with write-blocked evidence drive |

## Recipes

### Recipe 1: Acquire a disk image with a write blocker

Capture a forensic image of a suspect drive while preserving source integrity.

1. Connect the suspect drive through a hardware write blocker, then open Axiom Process.
2. Choose **Evidence Sources > Disk** and select the physical device from the list.
3. Pick image format (E01 or RAW), set compression and destination, then confirm the hash algorithm.
4. Start acquisition and verify the computed MD5/SHA-1 against the report on completion.

**Gotcha:** Acquiring over USB 2.0 silently throttles large drives; use USB 3.0 or SATA where possible.

### Recipe 2: Load a memory capture into a case

Bring a RAM dump into Axiom for artifact extraction alongside disk evidence.

1. Open Axiom Process and select **Evidence Sources > Memory**.
2. Browse to the raw memory file (`.raw`, `.mem`, or `.dmp`) and set the matching OS profile.
3. Add the memory source to the current case and enable artifact categories you need (processes, network, registry).
4. Process the case and review memory-specific artifacts in Axiom Examine.

**Gotcha:** A mismatched OS build profile produces empty or garbled artifact sets, so confirm the capture source.

### Recipe 3: Extract and parse a mobile device backup

Pull chat and app data from a phone backup into the case.

1. In Axiom Process choose **Evidence Sources > Mobile** and pick the platform (iOS or Android).
2. Select the connection type (full file system, backup, or logical) and complete the guided acquisition.
3. Enable communication and social app artifacts, then start processing.
4. In Axiom Examine, use the **Artifacts** view and filter by app to review messages.
​
**Gotcha:** Encrypted backups fail silently if the device passcode was not supplied during acquisition.

### Recipe 4: Build a timeline from multiple evidence sources

Merge disk, memory, and mobile events into a single chronological view.

1. Process all evidence sources into one case with timestamp-related artifacts enabled.
2. Open Axiom Examine and click **Timeline** in the left navigation.
3. Filter by date range and artifact type to narrow the view, then apply keyword or hash filters.
4. Export selected timeline rows to CSV or a report for the case file.

**Gotcha:** Time zone offsets across sources can shift events; verify the case time zone setting before analysis.

### Recipe 5: Search across a case with keywords and regular expressions

Find specific terms or patterns across all processed evidence.

1. In Axiom Examine open **Search** and choose **Keyword** or **Regex** mode.
2. Build the expression, optionally scoping to artifact type or evidence source.
3. Run the search and review hits in the results pane, then tag relevant items.
4. Add confirmed findings to the case bookmark set for reporting.

**Gotcha:** Regex searches over large images can run for hours; scope by evidence source to limit cost.

### Recipe 6: Export a filtered set and generate a report

Deliver reviewable findings to stakeholders without exposing the whole case.

1. Apply filters, tags, or a saved search to narrow the result set in Axiom Examine.
2. Select the rows to include, then choose **Export > Report**.
3. Pick the template (PDF, DOCX, or HTML), set branding and included columns, and confirm the destination.
4. Review the generated report for accuracy before distribution.

**Gotcha:** Exporting with tags missing from the template drops the tag column entirely from the output.

## FAQ

### Does Magnet Axiom process evidence on the same machine used for acquisition?

Yes, Axiom Process can acquire and process on one workstation, though large cases are faster with a separate processing node or distributed processing.

### Which image formats can Axiom Process write during acquisition?

E01, Ex01, and RAW formats are supported, with optional compression and configurable hash algorithms for verification.

### Can multiple examiners open the same Magnet Axiom case at once?

A case can be shared across examiners through case management features, but simultaneous editing of one case file is not supported and risks corruption.

### How does Axiom Examine handle encrypted mobile extractions?

Axiom Examine reads what was captured; if the acquisition step did not decrypt the backup or file system, the artifacts will be missing or partial.

## Notes

Magnet Axiom is a commercial product of Magnet Forensics. Windows, iOS, and Android are trademarks of their respective owners. Feature availability and system behavior vary by Axiom version and license tier.

<!-- m:01f6904309 -->

