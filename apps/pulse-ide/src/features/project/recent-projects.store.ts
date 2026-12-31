import { create } from "zustand";
import { persist } from "zustand/middleware";

const recentProjectLimit = 10;

export interface RecentProject {
	path: string;
	name: string;
}

interface RecentProjectsState {
	projects: RecentProject[];
	rememberProject: (project: RecentProject) => void;
	clearProjects: () => void;
}

export const useRecentProjectsStore = create<RecentProjectsState>()(
	persist(
		(set) => ({
			projects: [],
			rememberProject(project) {
				set(({ projects }) => ({
					projects: [
						project,
						...projects.filter(({ path }) => path !== project.path),
					].slice(0, recentProjectLimit),
				}));
			},
			clearProjects() {
				set({ projects: [] });
			},
		}),
		{
			name: "pulse-ide.recent-projects",
			partialize: ({ projects }) => ({ projects }),
			merge(persisted, current) {
				const projects = (persisted as { projects?: unknown } | undefined)
					?.projects;
				if (!Array.isArray(projects)) return current;
				const seen = new Set<string>();
				const valid = projects.filter((project): project is RecentProject => {
					if (
						!project ||
						typeof project.path !== "string" ||
						!project.path ||
						typeof project.name !== "string" ||
						!project.name ||
						seen.has(project.path)
					)
						return false;
					seen.add(project.path);
					return true;
				});
				return { ...current, projects: valid.slice(0, recentProjectLimit) };
			},
		},
	),
);
