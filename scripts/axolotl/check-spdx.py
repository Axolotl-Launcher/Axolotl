# SPDX-FileCopyrightText: 2026 Axolotl Team
# SPDX-License-Identifier: GPL-3.0-only

"""Run the repository's REUSE check with its explicit Skill exclusions."""

from collections.abc import Iterator
from pathlib import Path

from reuse.lint import format_plain
from reuse.project import Project
from reuse.report import ProjectReport


EXCLUDED_SKILLS = {
    # Imported from the former upstream .claude/skills tree. Its terms are unverified.
    "api-module",
    "figma-mcp",
    "i18n-pass",
    "tanstack-query",
    # External Skills with unverified terms in this repository.
    "oil-frontend",
    "oiloil-ui-ux-guide",
}


class RepositoryProject(Project):
    def all_files(self, directory: str | Path | None = None) -> Iterator[Path]:
        for path in super().all_files(directory):
            parts = path.relative_to(self.root).parts
            if (
                len(parts) >= 4
                and parts[:2] == (".agents", "skills")
                and parts[2] in EXCLUDED_SKILLS
            ):
                continue
            yield path


if __name__ == "__main__":
    root = Path(__file__).resolve().parents[2]
    project = RepositoryProject.from_directory(root)
    report = ProjectReport.generate(project, do_checksum=False)
    print("REUSE excludes these Skill directories: " + ", ".join(sorted(EXCLUDED_SKILLS)))
    print(format_plain(report), end="")
    raise SystemExit(0 if report.is_compliant else 1)
