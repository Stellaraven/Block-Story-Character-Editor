# todo

修复存档保存导致的数据问题
src-tauri\src\commands.rs

<!-- ## 刷怪箱编辑器

  总要求：让用户可以针对几种特定id的刷怪箱方块，编辑其条目内部的

  ```json
  {"Inventory_data_25_survival":45,}
  ```
  内部的值属性，该值与刷怪箱所指向的怪物相关，值与怪物的映射关系表在src\assets\Items\antique_spawner_mob_mapping.json
  中，
  ```json
  {
  "Inventory_name_25_survival":"Antique Spawner",
  "Inventory_count_25_survival":1,
  "Inventory_data_25_survival":45,
  }
``` -->

# done

## 每日任务状态一键重置

    每日任务状态检索：
    检索存档内容：
    实例：
    ```
    "Daily: Scary Giant_survival":"2025-11-09T00:00:00.0000000+08:00",
    "Quest: Scary Giant_survival":"#end",
    "Quest Complete: Scary Giant_survival":26,
    ```
    样例：
    ```
    "Daily: **Quest Name****difficulty**":"timestamp",
    "Quest: **Quest Name***difficulty**":"stat",
    "Quest Complete: **Quest Name***difficulty**":value,
    ```
    修改要求：
    前端：用户在按下重置按钮时，将上述每日任务相关条目内时间戳的日期修改为昨天，并且向后端请求检查每日任务完成数量，若返回结果为<=5,则将任务状态改为改为"daily"，否则改为"dailyPlus"。重置完成后，将提示用户存档内的每日任务已重置。
    后端：只有每日任务的状态需要修改，在根据样例进行检索时优先检索"Daily: **Quest Name**"，*"条目，随后对相应的Quest: **Quest Name**"根据**quest name**进行匹配，接着检查对应"Quest Complete: **Quest Name**"的value，当前端向后端发送重置请求时，检查所有任务完成数并将结果返回至前端，前端根据返回结果修改相应的任务状态。

    UI设计：
    使用和游戏内容关联的资源组，位置在存档列表上方，与难度调节按钮平齐，按钮本体长250px，宽48px，文字为白色，长宽36px，文字内容为"重置每日任务"。
    完成重置后弹出系统消息窗口，内部文字为：“"存档名称"的每日任务已重置”。

## 成就进度修改

    成就进度修改：
    检索存档内容：
    实例：
    ```
    "Achieve: Legendary Miner break _survival":100000,
    "Achieve: Dragon Slayer kill 48_survival":25,
    ```
    样例：
    ```
    "Achieve: "title" "type" "string"**difficulty**":value,
    ```
    修改要求：

    后端：从BlockStory_SaveDunper\src-tauri\database\achievements_database.json文件中读取成就数据，筛选其中所有count值大于1的成就，根据成就的title匹配玩家存档中的成就数据，找到相应的成就进度条目，将对应的成就条目与value值发送到前端让用户进行修改。样例中的"string"字符串可能为数字或者空，不需要做出任何改动

    前端：成就修改器模块放置于中间编辑区域，触发按钮位于左下方刷怪箱编辑器下面，打开时显示当前存档中由后端指定的成就的进度，进度需要列成一列多行的表格，用户可以选择相应的成就进行进度修改。成就进度显示效果为：左侧显示成就的名字与title，右侧显示一个由滑块编辑的进度条，用户可以拖动滑块或者输入数值对成就进度进行编辑，滑块控制的数值中，最大值由映射表内对应任务的"count"值决定，最小值为1，此外，用户在输入时只能输入数字，输入其他字符将被忽略。当用户输入的数值大于最大值或者低于最小值，则会自动调整到合理范围内。

    ui设计：
    按钮同物品查看器与刷怪箱编辑器的按钮设计，按钮位置在刷怪箱编辑器下方。
    中间成就进度表格的背景，文本框等ui元素使用游戏内容关联的资源组，每个表格左侧1/3区域放置一个用于显示成就名称的文本框，距离表格上下边界4px，且距离表格左边界6px，鼠标移到文本框上方时显示数据表内对应成就的"requirement":"description"内容右侧2/3区域放置一个用于编辑进度的滑块与滑动条，滑动条的长度为区域长度的3/4，默认距离表格右边界6px，距离表格上下边界4px；滑块长10px，宽度为表格宽度-4px，成就进度数字显示为当前值/最大值，位于滑动条贴图内右侧，滑动条底色为绿色，字体为白色。

## 物品栏编辑器补充

    数量编辑：用户点击图标后可以通过双击右下方的数字来对物品数量进行编辑
    物品拖动：用户可以通过长按拖动图标，并将其拖到表格中其他的位置来调整排序或者与其他物品交换位置

## 物品查看器

    总要求，让用户可以查看所有物品，并将物品拖动到右侧的栏位中进行替换

    物品表：数据库为BlockStory_SaveDunper\src-tauri\database\items_database.json,整体为表格，列数为4，行数自动补齐，单元格内物品格式参考src\components\InventoryDisplay\InventorySlot.vue 内部的格式，但是需要做出修改：在每个单元格内物品贴图的下方要显示物品的中英文，且物品表为vue.draggable中的复制表。物品排序按id进行排序

    前端：要求物品查看器的复制表拥有以下样例中的复制表的特性（元素可以被拖拽到目标表，但是不能拖拽到复制表中）,且拖拽到目标表时会替换目标表格中的元素

    ```vue
    <template>
  <div class="row">
    <div class="col-3">
      <h3>Draggable 1</h3>
      <draggable
        class="dragArea list-group"
        :list="list1"
        :group="{ name: 'people', pull: 'clone', put: false }"
        :clone="cloneDog"
        @change="log"
        item-key="id"
      >
        <template #item="{ element }">
          <div class="list-group-item">
            {{ element.name }}
          </div>
        </template>
      </draggable>
    </div>

    <div class="col-3">
      <h3>Draggable 2</h3>
      <draggable
        class="dragArea list-group"
        :list="list2"
        group="people"
        @change="log"
        item-key="id"
      >
        <template #item="{ element }">
          <div class="list-group-item">
            {{ element.name }}
          </div>
        </template>
      </draggable>
    </div>

    <rawDisplayer class="col-3" :value="list1" title="List 1" />

    <rawDisplayer class="col-3" :value="list2" title="List 2" />
  </div>
</template>

<script>
import draggable from "@/vuedraggable";
let idGlobal = 8;
export default {
  name: "custom-clone",
  display: "Custom Clone",
  order: 3,
  components: {
    draggable
  },
  data() {
    return {
      list1: [
        { name: "dog 1", id: 1 },
        { name: "dog 2", id: 2 },
        { name: "dog 3", id: 3 },
        { name: "dog 4", id: 4 }
      ],
      list2: [
        { name: "cat 5", id: 5 },
        { name: "cat 6", id: 6 },
        { name: "cat 7", id: 7 }
      ]
    };
  },
  methods: {
    log: function(evt) {
      window.console.log(evt);
    },
    cloneDog({ id }) {
      return {
        id: idGlobal++,
        name: `cat ${id}`
      };
    }
  }
};
</script>
<style scoped></style>
```
此外，前端还需要添加搜索栏功能，在搜索栏内搜索物品中文或者英文都能搜索到对应的物品，搜索栏位于物品查看器的顶部，搜索栏内的输入框可以输入中文或者英文，搜索模式为补全匹配，即按照目前输入的内容自动执行搜索并按id顺序列出所有的结果，比如搜索“Sword”时会按照匹配顺序返回所有包含“Sword”的物品，搜索结果以列表形式覆盖物品表，用户可以通过清空搜索栏来恢复物品表的显示
