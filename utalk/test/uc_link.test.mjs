import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  parseCourseLink, norm, nameVariants, courseEntries, rankEntries, chooseTarget,
  saveSelection, loadSelection, clearSelection,
} from '../ucampus/scripts/uc_link.mjs';

const courses = [
  {
    id: 350472, name: '2026级大学英语（陈雪）', classId: '1835892068626030777', className: '周阳周二12', gradeName: '2026',
    courseResourceList: [
      { id: 20001211125, resourceId: 'course-v2:Unipus+nhce_v4_rw_1+20230116', instanceId: 'course-v2:7585704ee002463+nhce_v4_rw_1+20230116', strategyId: 1290477, name: '新视野大学英语（第四版）读写教程1', finishPointNum: 0, totalPointNum: 281 },
      { id: 20001211033, resourceId: 'course-v2:Unipus+nhce_4_vls_1+20240205', instanceId: 'course-v2:7585704ef012463+nhce_4_vls_1+20240205', strategyId: 1290395, name: '新视野大学英语（第四版）视听说教程1', finishPointNum: 146, totalPointNum: 146 },
    ],
  },
  {
    id: 400000, name: '新工科大学英语（李四）', classId: '1900000000000000001', className: '一班', gradeName: '2026',
    courseResourceList: [
      { id: 30001, resourceId: 'course-v2:Unipus+neeu_1+2024', instanceId: 'course-v2:abcdef+neeu_1+2024', strategyId: 77, name: '新工科大学英语综合教程1', finishPointNum: 3, totalPointNum: 100 },
    ],
  },
];
const entries = courseEntries(courses);
const cm = n => 'https://uai.unipus.cn/app/cmgt/course-management?tutorialName=' + encodeURIComponent(n);
const RW = 'course-v2:7585704ee002463+nhce_v4_rw_1+20230116';
const VLS = 'course-v2:7585704ef012463+nhce_4_vls_1+20240205';

test('parseCourseLink：课程管理链接 → 教材名', () => {
  const p = parseCourseLink(cm('新工科大学英语'));
  assert.equal(p.kind, 'name');
  assert.equal(p.tutorialName, '新工科大学英语');
});

test('parseCourseLink：播放器链接 → 班级号 + 课程实例 + 组路径', () => {
  const p = parseCourseLink('https://ucontent.unipus.cn/_explorationpc_default/pc.html?cid=1835892068626030777&appid=116#/' + RW + '/courseware/u1/g1');
  assert.equal(p.kind, 'id');
  assert.equal(p.classId, '1835892068626030777');
  assert.equal(p.instanceId, RW);
  assert.deepEqual(p.groupPath, ['u1', 'g1']);
});

test('parseCourseLink：纯名字 / 没课程信息的链接 / 空串', () => {
  assert.equal(parseCourseLink('视听说').tutorialName, '视听说');
  assert.equal(parseCourseLink('https://uai.unipus.cn/app/cmgt/course-management?from=home').kind, 'unknown');
  assert.throws(() => parseCourseLink('   '), /链接是空的/);
});

test('norm / nameVariants：全角括号、空格、版本与册次尾巴', () => {
  assert.equal(norm('新视野大学英语（第四版） 读写教程1'), '新视野大学英语第四版读写教程1');
  const v = nameVariants(entries[0]);
  assert.ok(v.includes('新视野大学英语第四版读写教程1'));
  assert.ok(v.includes('新视野大学英语'), '去掉版本与「读写教程1」后的系列名');
});

test('rankEntries：精确名 > 系列名 > 无关', () => {
  const exact = rankEntries(parseCourseLink(cm('新视野大学英语（第四版）读写教程1')), entries);
  assert.equal(exact[0].entry.instanceId, RW);
  assert.equal(exact[0].score, 100);
  assert.equal(exact[1].entry.instanceId, VLS);
  assert.ok(exact[1].score < 100, '视听说那本只是「链接名包含系列名」，分数更低');
  assert.equal(rankEntries(parseCourseLink(cm('新工科大学英语')), entries).length, 1);
  assert.equal(rankEntries(parseCourseLink(cm('高等数学')), entries).length, 0);
});

test('chooseTarget：系列名歧义 → 让人挑；播放器链接 → 唯一', () => {
  const amb = chooseTarget(entries, { link: cm('新视野大学英语') });
  assert.equal(amb.entry, null);
  assert.equal(amb.reason, '匹配到多本');
  assert.equal(amb.candidates.length, 2);
  const one = chooseTarget(entries, { link: 'https://ucontent.unipus.cn/_explorationpc_default/pc.html?cid=1835892068626030777&appid=116#/' + VLS + '/courseware/x' });
  assert.equal(one.entry.instanceId, VLS);
  assert.equal(one.source, 'link');
});

test('chooseTarget：没匹配上 → 列出全部；--pick 序号 / instanceId；默认「视听说」', () => {
  const none = chooseTarget(entries, { link: cm('高等数学') });
  assert.equal(none.entry, null);
  assert.equal(none.candidates.length, entries.length);
  assert.equal(chooseTarget(entries, { pick: '2' }).entry.instanceId, VLS);
  assert.equal(chooseTarget(entries, { pick: RW }).entry.instanceId, RW);
  assert.throws(() => chooseTarget(entries, { pick: '99' }), /对不上/);
  assert.equal(chooseTarget(entries).entry.instanceId, VLS);
  assert.equal(chooseTarget(entries).source, 'default');
});

test('选择记忆：保存 → 沿用 → 清除', () => {
  const home = fs.mkdtempSync(path.join(os.tmpdir(), 'uc-sel-'));
  assert.equal(loadSelection(home), null);
  const chosen = chooseTarget(entries, { link: cm('新工科大学英语综合教程1') });
  saveSelection(home, chosen.entry, { source: 'link' });
  const again = chooseTarget(entries, { home });
  assert.equal(again.source, 'saved');
  assert.equal(again.entry.instanceId, 'course-v2:abcdef+neeu_1+2024');
  assert.equal(clearSelection(home), true);
  assert.equal(loadSelection(home), null);
  assert.equal(chooseTarget(entries, { home }).source, 'default');
  fs.rmSync(home, { recursive: true, force: true });
});

test('chooseTarget：没有课程 / 链接里没有课程信息', () => {
  assert.throws(() => chooseTarget([], {}), /没有课程/);
  assert.throws(() => chooseTarget(entries, { link: 'https://uai.unipus.cn/app/cmgt/course-management?from=home' }), /没有课程信息/);
});
