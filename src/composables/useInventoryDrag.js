// 统一的背包拖拽与交换预览状态管理（固定槽位网格，无 DOM 重排）
import { reactive, computed } from 'vue';

// 模块级单例状态，供右侧背包栏与中间栏跨组件共享
const dragState = reactive({
  active: false,
  // 拖拽来源类型: 'inventory' | 'catalog' | null
  sourceType: null,
  // 来源面板标识（同时作为存档字段前缀）: 'Inventory' | 'QuickSlot' | 宠物英文名
  sourcePanel: null,
  // 来源槽位 ID（仅 sourceType === 'inventory' 时有效）
  sourceSlotId: null,
  // 被拖拽物品的快照
  item: null,
  // 当前悬停目标: { type: 'slot', panelId, slotId } | { type: 'delete' } | null
  hoverTarget: null
});

/**
 * 重置所有拖拽状态
 */
export function resetDragState() {
  dragState.active = false;
  dragState.sourceType = null;
  dragState.sourcePanel = null;
  dragState.sourceSlotId = null;
  dragState.item = null;
  dragState.hoverTarget = null;
}

/**
 * 为拖拽设置居中的物品图标残影（若存在已加载的图片元素）
 */
function applyDragImage(event, selector) {
  if (!event?.dataTransfer || !event.currentTarget) return;
  const img = event.currentTarget.querySelector(selector);
  if (img && img.complete && img.naturalWidth > 0) {
    const offsetX = Math.round((img.offsetWidth || 64) / 2);
    const offsetY = Math.round((img.offsetHeight || 64) / 2);
    event.dataTransfer.setDragImage(img, offsetX, offsetY);
  }
}

/**
 * 读写存档中的单个槽位数据
 */
export function readSlotFromSave(store, prefix, slotId) {
  if (!store.decryptedData) {
    return { slotId, itemName: '', itemCount: 0, itemData: null };
  }

  const suffix = store.currentSuffix;
  const nameKey = `${prefix}_name_${slotId}${suffix}`;
  const countKey = `${prefix}_count_${slotId}${suffix}`;
  const dataKey = `${prefix}_data_${slotId}${suffix}`;

  const rawData = store.decryptedData[dataKey];
  return {
    slotId,
    itemName: store.decryptedData[nameKey] || '',
    itemCount: parseInt(store.decryptedData[countKey], 10) || 0,
    itemData: rawData !== undefined && rawData !== null ? parseInt(rawData, 10) : null
  };
}

/**
 * 更新槽位数量
 */
export function updateSlotCountInSave(store, prefix, slotId, newCount) {
  if (!store.decryptedData) return;
  const suffix = store.currentSuffix;
  store.decryptedData[`${prefix}_count_${slotId}${suffix}`] = newCount;
}

/**
 * 交换两个槽位的物品（支持同面板或跨面板交换，包含 name、count、data）
 */
export function swapSlotsInSave(
  store,
  sourcePrefix,
  sourceSlotId,
  targetPrefix,
  targetSlotId
) {
  if (
    !store.decryptedData ||
    (sourcePrefix === targetPrefix && sourceSlotId === targetSlotId)
  ) {
    return;
  }

  const suffix = store.currentSuffix;
  const sourceNameKey = `${sourcePrefix}_name_${sourceSlotId}${suffix}`;
  const sourceCountKey = `${sourcePrefix}_count_${sourceSlotId}${suffix}`;
  const sourceDataKey = `${sourcePrefix}_data_${sourceSlotId}${suffix}`;

  const targetNameKey = `${targetPrefix}_name_${targetSlotId}${suffix}`;
  const targetCountKey = `${targetPrefix}_count_${targetSlotId}${suffix}`;
  const targetDataKey = `${targetPrefix}_data_${targetSlotId}${suffix}`;

  const tempName = store.decryptedData[sourceNameKey];
  const tempCount = store.decryptedData[sourceCountKey];
  const sourceHasData =
    store.decryptedData[sourceDataKey] !== undefined &&
    store.decryptedData[sourceDataKey] !== null;
  const targetHasData =
    store.decryptedData[targetDataKey] !== undefined &&
    store.decryptedData[targetDataKey] !== null;
  const tempData = store.decryptedData[sourceDataKey];

  store.decryptedData[sourceNameKey] = store.decryptedData[targetNameKey] || '';
  store.decryptedData[sourceCountKey] = store.decryptedData[targetCountKey] || 0;
  store.decryptedData[targetNameKey] = tempName || '';
  store.decryptedData[targetCountKey] = tempCount || 0;

  if (targetHasData) {
    store.decryptedData[sourceDataKey] = store.decryptedData[targetDataKey];
  } else if (sourceDataKey in store.decryptedData) {
    delete store.decryptedData[sourceDataKey];
  }

  if (sourceHasData) {
    store.decryptedData[targetDataKey] = tempData;
  } else if (targetDataKey in store.decryptedData) {
    delete store.decryptedData[targetDataKey];
  }
}

/**
 * 用目录物品（物品查看器 / 刷怪箱编辑器）替换目标槽位
 */
export function placeCatalogItemInSave(store, prefix, targetSlotId, catalogItem) {
  if (!store.decryptedData || !catalogItem) return;

  const suffix = store.currentSuffix;
  const targetNameKey = `${prefix}_name_${targetSlotId}${suffix}`;
  const targetCountKey = `${prefix}_count_${targetSlotId}${suffix}`;
  const targetDataKey = `${prefix}_data_${targetSlotId}${suffix}`;

  store.decryptedData[targetNameKey] = catalogItem.name_en;
  store.decryptedData[targetCountKey] = 1;

  if (catalogItem.data !== undefined && catalogItem.data !== null) {
    store.decryptedData[targetDataKey] = catalogItem.data;
  } else if (targetDataKey in store.decryptedData) {
    delete store.decryptedData[targetDataKey];
  }
}

/**
 * 清空指定槽位（拖入中间栏删除时调用）
 */
export function clearSlotInSave(store, prefix, slotId) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;
  const nameKey = `${prefix}_name_${slotId}${suffix}`;
  const countKey = `${prefix}_count_${slotId}${suffix}`;
  const dataKey = `${prefix}_data_${slotId}${suffix}`;

  store.decryptedData[nameKey] = '';
  store.decryptedData[countKey] = 0;

  if (dataKey in store.decryptedData) {
    delete store.decryptedData[dataKey];
  }
}

/**
 * 背包拖拽组合式函数
 */
export function useInventoryDrag() {
  const isDragging = computed(() => dragState.active);
  const isDraggingInventoryItem = computed(
    () => dragState.active && dragState.sourceType === 'inventory'
  );
  const isHoveringDeleteZone = computed(
    () =>
      dragState.active &&
      dragState.sourceType === 'inventory' &&
      dragState.hoverTarget?.type === 'delete'
  );

  // 开始拖拽背包/快捷栏/宠物栏内的物品
  function startInventoryDrag(event, { panelId, slotId, itemName, itemCount, itemData }) {
    if (!itemName || itemName.trim() === '') {
      event.preventDefault();
      return;
    }

    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', `${panelId}:${slotId}`);
      applyDragImage(event, '.item-icon');
    }

    dragState.active = true;
    dragState.sourceType = 'inventory';
    dragState.sourcePanel = panelId;
    dragState.sourceSlotId = slotId;
    dragState.item = {
      name_en: itemName,
      count: itemCount,
      data: itemData
    };
    dragState.hoverTarget = null;
  }

  // 开始拖拽中间栏（物品查看器 / 刷怪箱编辑器）中的目录物品
  function startCatalogDrag(event, item, iconSelector = '.item-icon') {
    if (!item?.name_en) {
      event.preventDefault();
      return;
    }

    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'copy';
      event.dataTransfer.setData('text/plain', item.name_en);
      applyDragImage(event, iconSelector);
    }

    dragState.active = true;
    dragState.sourceType = 'catalog';
    dragState.sourcePanel = null;
    dragState.sourceSlotId = null;
    dragState.item = {
      id: item.id,
      name_en: item.name_en,
      name_zh: item.name_zh,
      databaseID: item.databaseID,
      icon_path: item.icon_path,
      data: item.data ?? null
    };
    dragState.hoverTarget = null;
  }

  // 拖拽悬停到某个背包槽位上（targetSlotSnapshot 用于跨面板两格交换预览）
  function hoverSlot(event, panelId, slotId, targetSlotSnapshot = null) {
    if (!dragState.active) return;

    const canDrop =
      dragState.sourceType === 'catalog' || dragState.sourceType === 'inventory';

    if (!canDrop) return;

    event.preventDefault();
    if (event.dataTransfer) {
      event.dataTransfer.dropEffect = dragState.sourceType === 'catalog' ? 'copy' : 'move';
    }

    if (
      dragState.hoverTarget?.type !== 'slot' ||
      dragState.hoverTarget.panelId !== panelId ||
      dragState.hoverTarget.slotId !== slotId
    ) {
      dragState.hoverTarget = {
        type: 'slot',
        panelId,
        slotId,
        slot: targetSlotSnapshot
          ? {
              itemName: targetSlotSnapshot.itemName || '',
              itemCount: targetSlotSnapshot.itemCount || 0,
              itemData: targetSlotSnapshot.itemData ?? null
            }
          : null
      };
    }
  }

  // 拖拽离开某个背包槽位
  function leaveSlot(event, panelId, slotId) {
    if (!dragState.active) return;
    if (event.currentTarget && event.relatedTarget && event.currentTarget.contains(event.relatedTarget)) {
      return;
    }
    if (
      dragState.hoverTarget?.type === 'slot' &&
      dragState.hoverTarget.panelId === panelId &&
      dragState.hoverTarget.slotId === slotId
    ) {
      dragState.hoverTarget = null;
    }
  }

  // 在某个背包槽位上释放
  function dropOnSlot(event, store, panelId, targetSlotId) {
    if (!dragState.active) return;
    event.preventDefault();

    if (dragState.sourceType === 'inventory' && dragState.sourcePanel && dragState.sourceSlotId !== null) {
      if (dragState.sourcePanel !== panelId || dragState.sourceSlotId !== targetSlotId) {
        swapSlotsInSave(store, dragState.sourcePanel, dragState.sourceSlotId, panelId, targetSlotId);
      }
    } else if (dragState.sourceType === 'catalog' && dragState.item) {
      placeCatalogItemInSave(store, panelId, targetSlotId, dragState.item);
    }

    resetDragState();
  }

  // 拖拽背包物品悬停到中间栏删除区
  function hoverDeleteZone(event) {
    if (!dragState.active || dragState.sourceType !== 'inventory') return;

    event.preventDefault();
    if (event.dataTransfer) {
      event.dataTransfer.dropEffect = 'move';
    }

    if (dragState.hoverTarget?.type !== 'delete') {
      dragState.hoverTarget = { type: 'delete' };
    }
  }

  // 拖拽离开中间栏删除区
  function leaveDeleteZone(event) {
    if (!dragState.active || dragState.sourceType !== 'inventory') return;
    if (event.currentTarget && event.relatedTarget && event.currentTarget.contains(event.relatedTarget)) {
      return;
    }
    if (dragState.hoverTarget?.type === 'delete') {
      dragState.hoverTarget = null;
    }
  }

  // 在中间栏删除区释放背包物品
  function dropOnDeleteZone(event, store) {
    if (!dragState.active || dragState.sourceType !== 'inventory') return;
    event.preventDefault();

    if (dragState.sourcePanel && dragState.sourceSlotId !== null) {
      clearSlotInSave(store, dragState.sourcePanel, dragState.sourceSlotId);
    }

    resetDragState();
  }

  /**
   * 计算某面板下所有固定槽位的展示数据（包含两格交换预览 / 替换预览 / 待删除预览）
   * 支持同面板及同屏跨面板（如快捷栏 ↔ 制作栏）交换预览；
   * 固定槽位数量与排列顺序永远不变，不会触发其余格子重排。
   */
  function buildPreviewSlots(panelId, rawSlots) {
    if (!dragState.active) {
      return rawSlots.map(slot => ({ ...slot, previewMode: null }));
    }

    // 情况 1：栏位物品拖动并悬停到另一槽位（同面板或跨面板） -> 仅交换源槽位与目标槽位的预览内容
    if (
      dragState.sourceType === 'inventory' &&
      dragState.hoverTarget?.type === 'slot' &&
      (dragState.hoverTarget.panelId !== dragState.sourcePanel ||
        dragState.hoverTarget.slotId !== dragState.sourceSlotId)
    ) {
      const srcPanel = dragState.sourcePanel;
      const srcId = dragState.sourceSlotId;
      const dstPanel = dragState.hoverTarget.panelId;
      const dstId = dragState.hoverTarget.slotId;

      const sourceItem = dragState.item
        ? {
            itemName: dragState.item.name_en || '',
            itemCount: dragState.item.count || 0,
            itemData: dragState.item.data ?? null
          }
        : rawSlots.find(s => s.slotId === srcId) || null;

      const targetItem =
        dstPanel === panelId
          ? rawSlots.find(s => s.slotId === dstId) || null
          : dragState.hoverTarget.slot || null;

      if (sourceItem && (panelId === srcPanel || panelId === dstPanel)) {
        return rawSlots.map(slot => {
          if (panelId === srcPanel && slot.slotId === srcId && targetItem) {
            return {
              slotId: slot.slotId,
              itemName: targetItem.itemName,
              itemCount: targetItem.itemCount,
              itemData: targetItem.itemData,
              previewMode: 'swap-source'
            };
          }
          if (panelId === dstPanel && slot.slotId === dstId) {
            return {
              slotId: slot.slotId,
              itemName: sourceItem.itemName,
              itemCount: sourceItem.itemCount,
              itemData: sourceItem.itemData,
              previewMode: 'swap-target'
            };
          }
          return { ...slot, previewMode: null };
        });
      }
    }

    // 情况 2：同一面板内拖动，悬停到中间栏删除区 -> 源槽位显示待删除状态
    if (
      dragState.sourceType === 'inventory' &&
      dragState.sourcePanel === panelId &&
      dragState.hoverTarget?.type === 'delete'
    ) {
      return rawSlots.map(slot => ({
        ...slot,
        previewMode: slot.slotId === dragState.sourceSlotId ? 'delete-source' : null
      }));
    }

    // 情况 3：同一面板内拖动，尚未悬停到其他槽位 -> 源槽位标记为拖拽中
    if (dragState.sourceType === 'inventory' && dragState.sourcePanel === panelId) {
      return rawSlots.map(slot => ({
        ...slot,
        previewMode: slot.slotId === dragState.sourceSlotId ? 'dragging-source' : null
      }));
    }

    // 情况 4：从中间栏拖入目录物品并悬停到目标槽位 -> 仅目标槽位预览替换效果
    if (
      dragState.sourceType === 'catalog' &&
      dragState.item &&
      dragState.hoverTarget?.type === 'slot' &&
      dragState.hoverTarget.panelId === panelId
    ) {
      const targetId = dragState.hoverTarget.slotId;
      return rawSlots.map(slot => {
        if (slot.slotId === targetId) {
          return {
            slotId: slot.slotId,
            itemName: dragState.item.name_en,
            itemCount: 1,
            itemData: dragState.item.data ?? null,
            previewMode: 'replace-target'
          };
        }
        return { ...slot, previewMode: null };
      });
    }

    return rawSlots.map(slot => ({ ...slot, previewMode: null }));
  }

  return {
    dragState,
    isDragging,
    isDraggingInventoryItem,
    isHoveringDeleteZone,
    startInventoryDrag,
    startCatalogDrag,
    hoverSlot,
    leaveSlot,
    dropOnSlot,
    hoverDeleteZone,
    leaveDeleteZone,
    dropOnDeleteZone,
    endDrag: resetDragState,
    buildPreviewSlots
  };
}
