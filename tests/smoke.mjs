import { start, seed, date } from './runner.mjs';
import assert from 'node:assert/strict';
await start(4287, async ({ page, click, shot, loc, store, reset }) => {
  const save = async () => {
    await loc('footer .primary').click();
    await loc('dialog').waitFor({ state: 'detached' });
  };
  const close = () => page.keyboard.press('Escape');
  const attach = async (...names) => {
    const chooser = page.waitForEvent('filechooser');
    await loc('button').filter({ hasText: '上传资料' }).last().click();
    await (
      await chooser
    ).setFiles(
      names.map((name) => ({
        name,
        mimeType: 'text/plain',
        buffer: Buffer.from(name + '\n第一项：确认嘉宾名单\n第二项：准备场地布置图'),
      })),
    );
    await page.getByText(/已入库/).waitFor();
  };
  await reset({
    ...seed,
    files: seed.files.slice(0, 1),
    todos: seed.todos.slice(0, 4).map((t) => ({ ...t, fileIds: [] })),
  });
  await click('写一条');
  await loc('.body').fill('整理评审反馈\n确认下轮评审时间');
  await save();
  await loc('.memoRow').filter({ hasText: '整理评审反馈' }).getByTitle('转为待办').click();
  assert.equal(await loc('.big').inputValue(), '整理评审反馈');
  await loc('#taskEnd').fill('11:10');
  await attach('反馈摘要.txt', '评审要点.txt');
  await save();
  assert.equal((await store()).todos[0].fileIds.length, 2);
  await page.reload();
  await loc('.todoMain').filter({ hasText: '整理评审反馈' }).click();
  await shot('detail04');
  await loc('button[title=解除关联]').first().click();
  await close();
  await click('放弃修改');
  assert.equal((await store()).todos[0].fileIds.length, 2);
  await click('资料库');
  assert.equal(await loc('.fileRow').count(), 2);
  await attach('展品清单.txt');
  await loc('.fileName').filter({ hasText: '展品清单' }).click();
  await loc('pre').filter({ hasText: '准备场地布置图' }).waitFor();
  const tick = (s) => loc('.checks label').filter({ hasText: s }).click();
  await tick('确认场地');
  await tick('核对展品');
  await shot('link04');
  await save();
  assert.equal((await store()).todos.filter((t) => t.fileIds?.length === 1).length, 2);
  await page.reload();
  await click('资料库');
  await shot('library04');
  await loc('.fileLinks').filter({ hasText: '核对' }).click();
  assert.equal(await loc('input:checked').count(), 2);
  await tick('核对展品');
  await save();
  await loc('[title=用此资料新建待办]').first().click();
  await loc('.big').fill('根据清单采购');
  await save();
  const id = (await store()).files.find((f) => f.name === '展品清单.txt').id;
  assert.deepEqual((await store()).todos[0].fileIds, [id]);
  await click('工作台');
  await loc('.todoMain').filter({ hasText: '根据清单采购' }).click();
  await click('从资料库选择');
  await tick('反馈摘要');
  await save();
  assert.equal((await store()).todos[0].fileIds.length, 2);
  await loc('.todoMain').filter({ hasText: '根据清单采购' }).click();
  await loc('.linked .link').filter({ hasText: '展品清单' }).click();
  assert.equal(await loc('input:checked').count(), 2);
  await loc('.checks .row').filter({ hasText: '确认场地' }).getByTitle('查看待办').click();
  assert.equal(await loc('.big').inputValue(), '确认场地平面图');
  await close();
  const erase = async () => {
    await page.getByTitle('移除', { exact: true }).click();
    await click('确认移除');
  };
  await loc('.todoMain').filter({ hasText: '根据清单采购' }).click();
  await erase();
  assert.equal((await store()).files.length, 4);
  await loc('.memoName').filter({ hasText: '整理评审反馈' }).click();
  await erase();
  assert.equal((await store()).todos[0].noteId, undefined);
  await click('资料库');
  await loc('.fileName').filter({ hasText: '展品清单' }).click();
  await erase();
  const state = await store();
  assert.equal(
    state.todos.some((t) => t.fileIds?.includes(id)),
    false,
  );
  assert.equal(state.files.length, 3);
  assert.deepEqual(state.projects, seed.projects);
  assert.deepEqual(
    state.files.find((f) => f.pid),
    seed.files[0],
  );
  assert.deepEqual(state.templates, seed.templates);
  await page.keyboard.press('Control+k');
  await loc('.big').fill('旧项目');
  assert.equal(await loc('.result').count(), 0);
  await close();
  await click('工作台');
  await click('2026-12-31');
  await loc('.quick input').fill('检查联动');
  await page.keyboard.press('Enter');
  assert.equal((await store()).todos[0].due, '2026-12-31');
  await click('打开日历');
  await loc('.allDay .event').filter({ hasText: '检查联动' }).click();
  await loc('#taskDay').fill('');
  await save();
  await click('时间线');
  assert.match(await loc('[data-day=""]').innerText(), /检查联动/);
  await click('工作台');
  await click('新建待办');
  await attach('独立文件.txt');
  await close();
  await click('放弃修改');
  const after = await store();
  assert.equal(after.files.length, 4);
  assert(!after.todos.some((t) => t.fileIds?.includes(after.files[0].id)));
});
