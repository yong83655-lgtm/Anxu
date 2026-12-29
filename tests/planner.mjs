import { start, seed, date } from './runner.mjs';
import assert from 'node:assert/strict';
await start(4288, async ({ page, loc, click, shot, store, reset }) => {
  await shot('blank04');
  await reset(seed);
  await shot('desk04');
  assert.deepEqual(
    await loc('aside [aria-current],aside .nav[aria-label]').evaluateAll((nodes) =>
      nodes.map((n) => n.ariaLabel),
    ),
    ['工作台', '待办', '资料库'],
  );
  assert.equal(await loc('.todoRow.urgent').count(), 1);
  assert.equal(await loc('.todoRow.kind0').count(), 1);
  assert.match(await loc('.todoRow.urgent').innerText(), /剩 40 分钟/);
  await click('完成 确认场地平面图');
  assert.equal(await loc('.todoRow.urgent').count(), 0);
  assert.equal(await loc('.attention').innerText(), '3');
  await click('撤销');
  await click('2026-12-30');
  assert.equal(await loc('.todoRow').count(), 1);
  await click('打开日历');
  await shot('week04');
  assert.equal(await loc('.weekHead .picked').getAttribute('aria-label'), '2026-12-30');
  await click('月');
  await shot('month04');
  await click('时间线');
  await loc('.timeline').evaluate((e) => (e.scrollTop = 0));
  await shot('line04');
  assert.equal(await loc('.timeline .todoRow').count(), seed.todos.length);
  assert.equal(await loc('[data-day=""] .todoRow').count(), 1);
  await click('日历');
  const slot = loc('.hourGrid>div:nth-child(4) .slot');
  const first = await slot.nth(17).boundingBox(),
    last = await slot.nth(21).boundingBox();
  await page.mouse.move(first.x + 6, first.y + 12);
  await page.mouse.down();
  await page.mouse.move(last.x + 6, last.y + 5, { steps: 5 });
  await loc('.dragRange').waitFor();
  await page.mouse.up();
  await loc('.slotEditor').waitFor();
  await shot('pick04');
  await click('详情');
  assert.equal(await loc('#taskDay').inputValue(), '2026-12-30');
  assert.equal(await loc('#taskTime').inputValue(), '08:30');
  assert.equal(await loc('#taskEnd').inputValue(), '11:00');
  await loc('.big').fill('拖选时段测试');
  await page.keyboard.press('Control+Enter');
  await loc('.timed').filter({ hasText: '拖选时段测试' }).click();
  await loc('#taskDay').fill(date);
  await loc('#taskEnd').fill('08:00');
  await loc('footer .primary').click();
  assert.match(await loc('footer [role=alert]').innerText(), /晚于/);
  await loc('#taskEnd').fill('10:44');
  await loc('footer .primary').click();
  await click('时间线');
  assert.match(await loc('.todoRow').filter({ hasText: '拖选时段测试' }).innerText(), /剩 24 分钟/);
  await page.clock.setFixedTime(new Date(date + 'T10:45:00'));
  await page.evaluate(() => window.dispatchEvent(new Event('focus')));
  assert.match(await loc('.todoRow').filter({ hasText: '拖选时段测试' }).innerText(), /已逾期/);
  await click('完成 拖选时段测试');
  await click('日历');
  await loc('.reminderLink').click();
  assert.equal(await loc('.timelineTools .selected').textContent(), '截止提醒4');
  assert.equal(await loc('.timeline .todoRow').count(), 4);
  await reset(seed);
  await page.setViewportSize({ width: 960, height: 620 });
  await click('深色');
  await shot('compact04');
  await click('打开日历');
  await shot('narrowweek04');
  await click('月');
  await shot('narrowmonth04');
  await click('资料库');
  await shot('narrowlib04');
  assert.equal((await store()).projects[0].name, '旧项目保留');
  await reset({
    ...seed,
    todos: [
      ['明天同一时间', '2026-12-30', '10:45'],
      ['超过一天', '2026-12-30', '10:46'],
      ['一小时整', date, '11:45'],
      ['本日全天', date, ''],
      ['无日期', '', ''],
      ['当前截止', date, '10:45'],
    ].map(([name, due, end], i) => ({
      name,
      due,
      end,
      id: 'edge' + i,
      note: '',
      pid: '',
      star: false,
      done: '',
    })),
  });
  assert.equal(await loc('.attention').innerText(), '4');
  assert.match(await loc('.todoRow.urgent').innerText(), /一小时整/);
  assert.match(await loc('.todoRow.kind0').innerText(), /当前截止/);
  assert.match(await loc('.todoRow').filter({ hasText: '明天同一时间' }).innerText(), /剩 24 小时/);
  assert.equal(await loc('.todoRow').filter({ hasText: '无日期' }).locator('.badge').count(), 0);
  assert.match(await loc('.todoRow').filter({ hasText: '本日全天' }).innerText(), /剩 13 小时 15 分钟/);
});
