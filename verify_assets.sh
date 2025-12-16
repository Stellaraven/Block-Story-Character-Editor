#!/bin/bash

# 静态资源路径验证脚本
# 用于检查项目中是否还存在错误的资源引用路径

echo "🔍 检查静态资源路径..."
echo ""

# 检查是否存在错误的绝对路径
echo "1️⃣  检查 JavaScript 中的错误绝对路径..."
ERRORS=$(grep -r "/src/assets/" src/ --include="*.vue" --include="*.js" | grep -v "url(" | grep -v "//" || echo "")
if [ -z "$ERRORS" ]; then
  echo "   ✅ 未发现错误的 JavaScript 绝对路径"
else
  echo "   ❌ 发现错误的路径："
  echo "$ERRORS"
fi

echo ""
echo "2️⃣  检查 CSS 中的错误路径..."
CSS_ERRORS=$(grep -r "url('./src/assets/" src/ --include="*.vue" || echo "")
if [ -z "$CSS_ERRORS" ]; then
  echo "   ✅ CSS 路径正确（已使用相对路径）"
else
  echo "   ❌ 发现错误的 CSS 路径："
  echo "$CSS_ERRORS"
fi

echo ""
echo "3️⃣  统计正确的 CSS 相对路径..."
CORRECT_CSS=$(grep -r "url('../../assets/" src/ --include="*.vue" | wc -l)
echo "   ✅ 找到 $CORRECT_CSS 处正确的 CSS 相对路径"

echo ""
echo "4️⃣  检查是否使用了资源路径工具函数..."
TOOL_IMPORTS=$(grep -r "from.*assetPath" src/ --include="*.vue" | wc -l)
echo "   ✅ 找到 $TOOL_IMPORTS 个组件导入了资源路径工具"

echo ""
echo "5️⃣  检查物品数据库加载方式..."
DB_IMPORT=$(grep -r "import.*items_database.json" src/ --include="*.vue" --include="*.js" | wc -l)
echo "   ✅ 找到 $DB_IMPORT 处使用了动态 import 加载数据库"

echo ""
echo "📊 验证总结："
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
if [ -z "$ERRORS" ] && [ -z "$CSS_ERRORS" ]; then
  echo "✅ 所有静态资源路径已正确配置！"
  echo "✅ 可以安全进行生产构建"
else
  echo "⚠️  仍有部分路径需要修正，请检查上述错误"
fi
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
