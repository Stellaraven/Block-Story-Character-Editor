# todo

## 玩家&宠物属性编辑器

  玩家数据：
  ```json
  {
  "Skill Points":0,
  "Current Experience_survival":278751,
  "Max Health":1000.0,
  "Max Mana":100.0,
  "Max Breath":30.0,
  "Max Hunger":100.0,
  "Max Health Regen":0.3,
  "Max Mana Regen":1.0,
  "Max Hunger Regen":-0.05,
  "Max Walk Speed":1.999999,
  "Max Dig Speed":0.2000007,
  "Max Loot Distance":0.0,
  "Max Fly Speed":0.0,
  "Max Bow Damage":0.0,
  "Max Sword Damage":305.0,
  "Max Gun Damage":0.0,
  "Max Magic Damage":145.0,
  }
  ```

  宠物数据：
  ```json
  {
  "Eldriar(Clone) Current Experience_survival":16305,
  "Eldriar(Clone) Attack_survival":417.0,
  "Eldriar(Clone) Fireball_survival":422.0,
  "Eldriar(Clone) MaxHealth_survival":1770.0,
  }
  ```
  用户需要修改这些数据来实现对玩家和宠物的属性编辑。
  前端已经给玩家与宠物设计了单独的页面，参考EDITOR_ARCHITECTURE.md
  
  修改要求：
  前端：用户只能对数值进行手动编辑，需要修改的数值直接显示在条目后，且保持原始的数据类型（int，float等类型不需要变化），输入时只能输入数字，且值不能为负数。在用户修改完成后，也需要将输入的值修改为对应条目的数据类型。

  UI设计：
  所有相关的条目需要进行翻译并显示在属性编辑器区域的左侧，右侧放一个文本框，并显示可编辑的数值，对宠物同上。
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

## 值类型修复（2025-01-14 完成）

修复存档保存导致的数据问题
src-tauri\src\commands.rs

问题原因：部分值的类型不是浮点数导致游戏无法解析，进而使得存档损坏
解决方案：当指定条目的值为整数时，修改指定条目的值为浮点数，在后方加.0以将数值类型改为浮点数

**修复内容：**
1. 添加 `should_force_float()` 函数识别需要修复的键名
2. 添加 `ensure_float_value()` 函数执行类型转换
3. 在 `encrypt_and_save()` 中集成修复逻辑（保存存档时）
4. 在 `export_decrypted_json()` 中集成修复逻辑（导出 JSON 时）
5. 添加单元测试验证功能

**支持的属性：**
- 玩家属性（22 个）：Current Health, Max Health, Max Mana, 等
  - 支持所有难度：_survival, _hardcore, _creative, 无后缀（故事模式）
- 宠物属性（5 个）：Attack, Fireball, MaxHealth, CurHealth, Hunger
  - 支持格式：`PetName(Clone) AttributeName` 和 `PetName(Clone) AttributeName_difficulty`

详见：[FLOAT_FIX_REPORT.md](FLOAT_FIX_REPORT.md)

需要修复的条目参考如下：
```json
{
"Current Health_survival":12352.0,
"Max Health_survival":8430.0,
"Max Health Regen_survival":.3,
"Current Mana_survival":11010.0,
"Max Mana_survival":7650.0,
"Max Mana Regen_survival":1.0,
"Current Breath_survival":140.0,
"Max Breath_survival":100.0,
"Max Breath Regen_survival":.0,
"Max Armor_survival":.0,
"Max Loot Distance_survival":5.999996,
"Max Walk Speed_survival":.5,
"Max Fly Speed_survival":1.0,
"Max Dig Speed_survival":.2000007,
"Max Sword Damage_survival":845.0,
"Max Magic Damage_survival":845.0,
"Max Bow Force_survival":170.0,
"Max Bow Damage_survival":845.0,
"Max Gun Damage_survival":1020.0,
"Current Hunger_survival":73.46275,
"Max Hunger_survival":200.0,
"Max Hunger Regen_survival":-.08,

"Pet_name(Clone) Attack":265.0,
"Pet_name(Clone) Fireball":345.0,
"Pet_name(Clone) MaxHealth":1080.0,
"Pet_name(Clone) CurHealth":940.764,
"Pet_name(Clone) Hunger":1302.559,

}
```
上述条目的值均要保证为浮点数，否则游戏会在解析存档时出错并将上述值返回为默认值，导致进度重置或者存档损坏

## 刷怪箱编辑器

### 总要求：
  让用户可以针对几种特定id的刷怪箱方块，编辑其条目内部的

  ```json
  {"Inventory_data_25_survival":45,}
  ```
  内部的值属性，该值与刷怪箱所指向的怪物相关，值与怪物的映射关系表在src\assets\Items\antique_spawner_mob_mapping.json
  中。

  注意：能修改data的物品只能是以下物品：
  ```
  Yellow Flower
  Spider Web
  DuckSpawner
  Nest
  Antique Spawner
  Desert Bird Spawner
  ```

  src\assets\Items\antique_spawner_mob_mapping.json
  映射表中需要用到如下数据：
  ```json
      {
      "data": 116,
      "mob_type": "PeasantMale",
      "mob_id": 116,
      "display_name_en": "Countryman",
      "display_name_zh": "Countryman"
    },
  ```
  其中data为怪物的id，mob_type为怪物的类型，mob_id为怪物的id，该表中包含了所有刷怪箱方块所关联的怪物信息。

### UI设计：

  将中间编辑页面分成两块，上方部分为刷怪箱预览，下方为怪物选择栏位，刷怪箱预览区与怪物选择区的宽之比为2:5
  
#### 刷怪箱预览区：

  预览区域为一张表，两行三列，将下列物品名字与src\assets\Items\items_database.json中的数据进行匹配

  ```
  Yellow Flower
  Spider Web
  DuckSpawner
  Nest
  Antique Spawner
  Desert Bird Spawner
  ```

  匹配完后将所有种类的刷怪箱依次放入表格内，每个单元格的格式参考：src\components\InventoryDisplay\InventorySlot.vue 中物品栏的样式设计。
  
  当鼠标移动到物品图标上时，显示tooltip，内容为：第一行标注：{disaplay_name_zh}+{name_zh}，参考："泰德 仿古产卵"；第二行标注："怪物类型："+{display_name_en}；第三行标注："怪物id："+{data}。

  编辑完后用户需要将其从刷怪箱编辑器中拖到物品栏来实现添加功能，表格特性参考src\components\MiddleEditor\ItemBrowser.vue 中的复制表。

#### 刷怪箱编辑区

  怪物id表：格式为一行多列，id表元数据位于src\assets\Items\antique_spawner_mob_mapping.json
  ，每个单元格的内容包括

  ```json
  {
  "mob_type":"",
  "display_name_en":"",
  "display_name_zh":"",
  "mob_id":""
  }
  ```
  其中mob_type为怪物的类型，display_name_en为怪物的英文名，display_name_zh为怪物的中文名，mob_id为怪物的id。这四个条目在单元格中依次排列，中间用";"隔开。
  
  单元格设计成按钮的形式，在按下按钮后会变为激活态，并将刷怪箱预览区中的所有刷怪箱的id改成单元格中"mob_id"的值，按下其他的按钮后会将上方所有的刷怪箱id切换成对应的id。


  搜索栏：可以根据怪物的中文名，英文名与id进行搜索，搜索结果显示在表格中，搜索结果的排序规则为：匹配度越高的物品排在前面，匹配度相同的物品按照id排序。

## 三个特殊条件满足的成就
  
src-tauri\src\commands.rs 在成就检索上添加几个由特殊条目的值来满足成就条件的成就，条目如下：

"Distance Travelled In Vehicle":0,
"Distance Travelled In Vehicle_survival":24900,
"Distance Travelled Mounted":57776,
"Distance Travelled Mounted_survival":120872,
这两个条目所对应的成就在数据库src-tauri\database\achievements_database.json 中所对应的成就为：
"Distance Travelled In Vehicle" 对应了两个成就，其结构体分别为：
```json
    {
      "id": "Player_007",
      "title": "Stunt Tester",
      "title_cn": "特技测试员",
      "category": "Player",
      "category_id": 0,
      "hidden": false,
      "complete_quest": null,
      "npc": null,
      "requirement": {
        "type": "travel",
        "description": "驾驶载具行驶 25000 米 (25.0公里)",
        "parameters": {
          "type": "Vehicle",
          "distance": "25000"
        },
        "description_en": "Drive 25000 meters in vehicle"
      },
      "rewards": [
        {
          "type": "recipe",
          "description": "解锁配方: Locomotive",
          "parameters": {
            "recipe": "Locomotive"
          },
          "description_en": "Unlock recipe: Locomotive"
        }
      ]
    },
    {
      "id": "Player_008",
      "title": "Heroic Explorer",
      "title_cn": "英雄方块",
      "category": "Player",
      "category_id": 0,
      "hidden": true,
      "complete_quest": null,
      "npc": null,
      "requirement": {
        "type": "travel",
        "description": "驾驶载具行驶 75000 米 (75.0公里)",
        "parameters": {
          "type": "Vehicle",
          "distance": "75000"
        },
        "description_en": "Drive 75000 meters in vehicle"
      },
      "rewards": [
        {
          "type": "recipe",
          "description": "解锁配方: Airplane",
          "parameters": {
            "recipe": "Airplane"
          },
          "description_en": "Unlock recipe: Airplane"
        }
      ]
    },
```
成就条目"Distance Travelled Mounted"对应的成就结构体为：
```json
    {
      "id": "Player_006",
      "title": "Legendary Discoverer",
      "title_cn": "传奇矿工",
      "category": "Player",
      "category_id": 0,
      "hidden": false,
      "complete_quest": null,
      "npc": null,
      "requirement": {
        "type": "travel",
        "description": "骑乘生物行驶 50000 米 (50.0公里)",
        "parameters": {
          "type": "Mount",
          "distance": "50000"
        },
        "description_en": "Travel 50000 meters while mounted"
      },
      "rewards": [
        {
          "type": "recipe",
          "description": "解锁配方: Snowman",
          "parameters": {
            "recipe": "Snowman"
          },
          "description_en": "Unlock recipe: Snowman"
        }
      ]
    },

```
后端需要让前端通过编辑上面提到的条目的数值来修改这三个成就的进度。

