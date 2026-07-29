import { useCallback, useEffect, useRef, useState } from "react";
import type { SnapshotClient } from "../snapshot/client";
import type {
  CapabilityMatrixDto,
  McpInventoryDto,
  ScanSnapshotDto,
  SkillInventoryDto,
} from "../snapshot/types";

export interface ResourceState<T> {
  data?: T;
  error?: string;
  loading: boolean;
}

export function useInventory(client: SnapshotClient) {
  const [snapshot, setSnapshot] = useState<ResourceState<ScanSnapshotDto>>({
    loading: true,
  });
  const [skills, setSkills] = useState<ResourceState<SkillInventoryDto>>({
    loading: true,
  });
  const [mcp, setMcp] = useState<ResourceState<McpInventoryDto>>({
    loading: true,
  });
  const [matrix, setMatrix] = useState<ResourceState<CapabilityMatrixDto>>({
    loading: true,
  });
  const [refreshing, setRefreshing] = useState(false);
  const [refreshFailed, setRefreshFailed] = useState(false);
  const generation = useRef(0);
  const alive = useRef(true);

  const loadAssets = useCallback(
    async (currentGeneration: number) => {
      const [skillResult, mcpResult, matrixResult] = await Promise.allSettled([
        client.getSkillInventory(),
        client.getMcpInventory(),
        client.getCapabilityMatrix(),
      ]);
      if (!alive.current || currentGeneration !== generation.current) return;
      setSkills((current) =>
        skillResult.status === "fulfilled"
          ? { data: skillResult.value, loading: false }
          : { ...current, error: "skills", loading: false },
      );
      setMcp((current) =>
        mcpResult.status === "fulfilled"
          ? { data: mcpResult.value, loading: false }
          : { ...current, error: "mcp", loading: false },
      );
      setMatrix((current) =>
        matrixResult.status === "fulfilled"
          ? { data: matrixResult.value, loading: false }
          : { ...current, error: "matrix", loading: false },
      );
    },
    [client],
  );

  const refresh = useCallback(async () => {
    const currentGeneration = ++generation.current;
    setRefreshing(true);
    setRefreshFailed(false);
    try {
      await client.runQuickDiscovery();
      const refreshed = await client.getSnapshot();
      if (!alive.current || currentGeneration !== generation.current) return;
      setSnapshot({ data: refreshed, loading: false });
      await loadAssets(currentGeneration);
    } catch {
      if (alive.current && currentGeneration === generation.current) {
        setRefreshFailed(true);
      }
    } finally {
      if (alive.current && currentGeneration === generation.current) {
        setRefreshing(false);
      }
    }
  }, [client, loadAssets]);

  const reload = useCallback(async () => {
    const currentGeneration = ++generation.current;
    const refreshed = await client.getSnapshot();
    if (!alive.current || currentGeneration !== generation.current) return;
    setSnapshot({ data: refreshed, loading: false });
    await loadAssets(currentGeneration);
  }, [client, loadAssets]);

  useEffect(() => {
    alive.current = true;
    const initialGeneration = ++generation.current;
    async function loadInitial() {
      try {
        const cached = await client.getSnapshot();
        if (!alive.current || initialGeneration !== generation.current) return;
        setSnapshot({ data: cached, loading: false });
        void refresh();
        void loadAssets(generation.current);
      } catch {
        if (alive.current && initialGeneration === generation.current) {
          setSnapshot({ error: "snapshot", loading: false });
          setSkills({ loading: false });
          setMcp({ loading: false });
          setMatrix({ loading: false });
        }
      }
    }
    void loadInitial();
    return () => {
      alive.current = false;
      generation.current += 1;
    };
  }, [client, loadAssets, refresh]);

  return {
    snapshot,
    skills,
    mcp,
    matrix,
    refreshing,
    refreshFailed,
    refresh,
    reload,
  };
}
