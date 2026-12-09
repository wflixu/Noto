import { createPinia, defineStore } from "pinia";
import { reactive, ref, } from "vue";
import { IProject } from "../pages/project/interface";
import { IEditingInfo, IOutlineItem, SidebarType } from "../shared/interface";
import { set } from "radash";

const pinia = createPinia();
const EDITING_FILE = "EDITING_FILE";
const PROJECTS_KEY = "PROJECTS_KEY";
const EDITING_PROJECT = "EDITING_PROJECT";


const useSystemStoreHook = defineStore("system", () => {
  const storedEditingFile = window.localStorage.getItem(EDITING_FILE) ?? "";
  const initialEditingFilePath = storedEditingFile.endsWith(".typ") ? "" : storedEditingFile;
  if (storedEditingFile && !initialEditingFilePath) {
    window.localStorage.removeItem(EDITING_FILE);
  }
  const editingFilePath = ref(initialEditingFilePath);
  const setEditingFilePath = (val: string) => {
    editingFilePath.value = val;
    window.localStorage.setItem(EDITING_FILE, val);
  };

  const projects = reactive<IProject[]>(
    JSON.parse(window.localStorage.getItem(PROJECTS_KEY) ?? "[]")
  );
  const addProject = (p: IProject) => {
    projects.push(p);
    window.localStorage.setItem(PROJECTS_KEY, JSON.stringify(projects));
  };
  const deleteProject = (project: IProject) => {
    let index = projects.findIndex((item) => {
      return item.title == project.title;
    });
    projects.splice(index, 1);
    window.localStorage.setItem(PROJECTS_KEY, JSON.stringify(projects));
  };

  const editingProject = ref<IProject | null>(
    JSON.parse(window.localStorage.getItem(EDITING_PROJECT) ?? "null")
  );
  const selectProject = (pr: IProject | null) => {
    editingProject.value = pr;
    window.localStorage.setItem(EDITING_PROJECT, JSON.stringify(pr));
    setEditingFilePath('');
  };

  const showSidebar = ref(true);
  const toggleShowSidebar = (show?: boolean) => {
    showSidebar.value = show ?? !showSidebar.value;
  };

  const loading = ref(false);

  const setLoading = (state: boolean) => {
    loading.value = state;
  };


  const editingInfo = reactive<IEditingInfo>({
    wordCount: 0,
    charCount: 0,
    cursorLine: 1,
    cursorCol: 1,
  })

  const setEditingInfo = (data: Partial<IEditingInfo>) => {
    Object.assign(editingInfo, data);
  }

  const sidebarType = ref<SidebarType>('file');
  const setSidebarType = (type: SidebarType) => {
    sidebarType.value = type;
  }

  // 当前笔记大纲：编辑器负责在文档变化时重建，侧边栏只负责展示
  const outline = ref<IOutlineItem[]>([]);
  const setOutline = (items: IOutlineItem[]) => {
    outline.value = items;
  }


  return {
    loading,
    setLoading,

    showSidebar,
    toggleShowSidebar,

    editingProject,
    selectProject,
    projects,
    addProject,
    deleteProject,
    editingFilePath,
    setEditingFilePath,
    editingInfo,
    setEditingInfo,

    sidebarType,
    setSidebarType,

    outline,
    setOutline,
  };
});

export { pinia, useSystemStoreHook };
