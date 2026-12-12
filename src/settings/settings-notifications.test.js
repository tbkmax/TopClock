import assert from 'node:assert/strict';
import { test } from 'node:test';
import { notificationMethods } from './settings-notifications.js';

test('notification methods compose into Settings without reading Alpine state early', () => {
    const settings = { notifications: [], ...notificationMethods };
    assert.deepEqual(settings.notifications, []);
    assert.equal(typeof settings.reloadNotifications, 'function');
});
