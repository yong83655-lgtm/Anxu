import { chromium } from 'playwright-core';
import { preview } from 'vite';
import assert from 'node:assert/strict';
import { mkdirSync } from 'node:fs';
export const date = '2026-12-29';
export const seed = {
  version: 1,
  projects: [{ id: 'p', name: '旧项目保留' }],
  templates: [{ id: 'a' }],
  notes: ['冬季展览的动线建议', '与印刷厂沟通记录', '场地勘察备忘'].map((name, i) => ({
    id: 'n' + i,
    name,
    star: i === 0,
    body: ['入口处保留休息区，动线顺时针', '样品最迟周五寄出', '确认电源和临时储物区'][i],
    updated: +new Date(date + 'T09:00') - 86400000 * i,
  })),
  files: [
    { id: 'hidden', name: '旧项目资料', pid: 'p', path: 'legacy-path' },
    ...['参展作品清单.xlsx', '场地布置方案.pdf', '开幕日安排.txt'].map((name, i) => ({
      id: 'f' + i,
      name,
      pid: '',
      path: 'sample' + i,
      managed: true,
      size: 1024000 * (1 + i),
      updated: +new Date(date + 'T09:00') - 86400000 * i,
      relative: name,
    })),
  ],
  todos: [
    ['核对展品运输清单', '2026-12-28', '17:30', '', false, ['f0']],
    ['确认场地平面图', date, '11:00', '10:00', true, ['f1'], 'n0'],
    ['发送开幕邀请函', date, '14:00'],
    ['与策展团队碰面', date, '16:30', '15:00', false, ['f0', 'f2']],
    ['给印刷厂确认样稿', '2026-12-30', '14:30', '13:00'],
    ['预约设备调试', '2026-12-31', '12:00'],
    ['整理本周记录', '2027-01-02', ''],
    ['准备设计参考', '', ''],
    ['更新联系方式', date, '09:00'],
  ].map(([name, due, end, time = '', star = false, fileIds, noteId], i) => ({
    id: 't' + i,
    pid: i === 1 ? 'p' : '',
    name,
    note: '',
    due,
    time,
    end,
    done: i === 8 ? date : '',
    star,
    fileIds,
    noteId,
  })),
};
export async function start(port, fn) {
  mkdirSync('.cache', { recursive: true });
  const server = await preview({ preview: { host: '127.0.0.1', port, strictPort: true } });
  const browser = await chromium.launch({ channel: 'msedge', headless: true });
  const page = await browser.newPage({ viewport: { width: 1440, height: 860 } });
  const errors = [];
  page.on('pageerror', (e) => {
    errors.push(e.message);
    console.error(e);
  });
  page.on('console', (m) => {
    if (m.type() === 'error') errors.push(m.text());
  });
  page.setDefaultTimeout(3800);
  const loc = (s) => page.locator(s);
  const click = (name) => page.getByRole('button', { name, exact: true }).first().click();
  const shot = async (name) => {
    await page.mouse.move(3, 3);
    await page.waitForTimeout(300);
    await page.screenshot({ path: '.cache/' + name + '.png' });
  };
  const store = () => page.evaluate(() => JSON.parse(localStorage.getItem('anxur-v1')));
  const reset = async (data) => {
    await page.evaluate((v) => localStorage.setItem('anxur-v1', JSON.stringify(v)), data);
    await page.reload();
    await loc('header').waitFor();
  };
  try {
    await page.clock.setFixedTime(new Date(date + 'T10:20:00'));
    await page.goto('http://127.0.0.1:' + port);
    await loc('header').waitFor();
    await fn({ page, loc, click, shot, store, reset });
    assert.deepEqual(errors, []);
    console.log('OK', port);
  } catch (e) {
    await shot('failure' + port);
    throw e;
  } finally {
    await browser.close();
    await server.httpServer.close();
  }
}
