// utils/difficulty.js
// 难度模式辅助函数

export function difficultyToSuffix(difficulty) {
  const map = {
    creative: '_creative',
    hardcore: '_hardcore',
    survival: '_survival',
    story: ''
  };
  return map[difficulty] || '';
}

export function suffixToDifficulty(suffix) {
  const map = {
    '_creative': 'creative',
    '_hardcore': 'hardcore',
    '_survival': 'survival',
    '': 'story'
  };
  return map[suffix] || 'survival';
}
