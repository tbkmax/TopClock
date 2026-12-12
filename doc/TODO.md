(finished TODO will be in Completed.md, only search if necessary)
(UI design generally should follow DESIGN.md)

### TODO 1: basic feature implementations, On top clock (Completed)

### TODO 2: setting window (Completed)

### TODO 3: Clock tab in setting (Partially archive in Completed)

### TODO 4: General tab in setting (Completed)

### TODO 5: Add-on tab (Partially archive in Completed)
- [ ] Add-on improvements: Counter rename to Tracker: Automatically detect active use of user-configured apps or websites in TopClock. Decide how to detect a running source, define "active use," measure CPU/memory cost, and check Microsoft Store requirements before implementation. for future when user manually start/pause for count up or down the session will be consider as manual (or give this type a better name). Its Details view assigns each configured source a count-up or count-down type. Record when each source is active, its type, each session, overall time, and per-source totals for future graphs. The clock shows only the currently active source's session in `HH:MM:SS`, starting at zero each time; it does not show the aggregate. Follow Counter's color treatment. Offer auto-hide when no configured source is active (default off), and show a yellow setup reminder when no source is configured. If Tracker is combined and inactive, show only the other member while keeping its alignment. TopClock alone originates detection-based Start/Stop; a future web client may display synced status or history but cannot detect local activity. Tracker storage and detection are separate from the Counter database change. See the [connected time concept](concept/CONNECTED_TIME_MODEL.md). (for future web services is not mandatory web services, the main different between user sync with or not is web will have complete graph, leaderboard, report)
- [ ] Add-on Todo List improve: project: 
- [ ] Add-on Todo List improve: specific time: 
- [ ] Add-on Todo List improve: priority: star mark
- [ ] Add-on Todo List improve: sort: by due date, by priority, created date, manual (memorize user's arrange even switch to other)
- [ ] Add-on Todo List improve: search: by title or Description or project or tag
- [ ] Add-on Todo List improve: filter: due today, overdue, due this week, no due date
- [ ] Add-on Todo List improve: tag
- [ ] Add-on Todo List improve: created date, completed time, remind system: 
- [ ] Add-on Todo List improve: ToDo state: planned, in progress, completed
- [ ] Add-on Todo List improve: Gantt Chart: 
- [ ] Counter storage compatibility exit: Keep the old v2 tables as the real Default balance during the middle releases so an accidental launch of the immediately preceding build still works. After checking Microsoft Partner Center adoption and considering GitHub/developer installs, choose a final release deliberately; the example of five updates is not a fixed deadline. Migrate pure v1/v2 and staged databases into one schema without losing names, selection, balances, or history; remove the temporary two-storage-path code only after migration and downgrade-boundary tests. Follow [the implementation and removal plan](feature/COUNTER_COMPATIBILITY_ROLLOUT.md).
- [ ] every add-on will have `only display when pressing Interaction Modifier mode`, default is off, and is separate with different add-on

### TODO 6: Rename project, fix Readme, add icon (Completed)

### TODO 7: Shortcut Tab (Completed)

### TODO 8: Update system (Completed)

### TODO9: code structure maintain (Completed)

### TODO10: Publish (Completed)

### TODO 11: Pages (Completed)

### TODO 12: Mouse palette (Completed)

### TODO 13: First install tutorial  (Partially archive in Completed)
- [ ] fix other languages specific name didn't fit same in tutorial and real name 

### TODO 14: Notification Tab
- [ ] create a Notification page, it should have button to click to open setting page, but the default UI for Notification Tab should be clean, only have notification, setting button. notification will have read and unread state, and each notification will have send from which add-on, and what message. For UI difference in read and unread notification should be clear that for order unread will be at top and read will go to button and order in read and unread also order by when it sent. each notification card will also have delete button. UI design should follow DESIGN.md. For where entry of notification page should be will be replace where it is "CLOCK RUNNING v?.?.?" places completely (also don't need that green light use to show it works), and notification should use icon only and also consider the icon for if there is notification. For unread and read notification's difference should be different (read should not attract user's attention). for send from which add-on's add-on name should user some UI design to make it clear no just pure text. 
- [ ] Notification system: create a notification system that can use by different add-on, in general user can set that: how notification show (sound only, message only, sound+message(default)), what notification sound (user can pick, prepare different for user to pick), also consider about for rare case if two add-on send notification in exactly same time can handle well. For notification that only show sound will leave that notification as unread, but if notification have message it will mark read in Notification Tab even user didn't open Notification Tab. In add-on site will have permission to set notification always as read to prevent remind in Notification Tab (for example for timer that won't show any valuable message and normally only need sound to remind). And Notification system can accept add-on to set customize sound (which add-on page user can set different sound provide by add-on), but in notification setting can also set force all Notification use user set in Notification setting page (default off). have auto delete read Notification feature, default is 1 hour, user can set 1 hour, 1 day, 1 week, 1 month, never. add-on side also have can decide how notification show (sound only, message only, sound+message), which notification setting also can set force all Notification use user set in Notification setting. Also consider this system's different language capability issues, I currently think about to make it decide by add-on that sending and the message, other than user customize message will be possible to change language auto after change app language. Add-on can set notification that have to be hit check.
- [ ] Notification: Notification will not use window build-in one, it will be possible for each add-on have it own UI, for example for timer will like IPhone's timer which will have button for make sure user really see that timer when finished or remind me laster (snooze) and stop directly, so different add-on have some right to decide the UI it shows and button it has. the window it self will be TODO list window likes (if window it self is reuseable than user that directly or create a class and let both use that class for better management in future), which I expected different from TODO window can choose position, Notification will always in the most button (I user TODO list window as example to make sure if someone usually place TopClock at button of screen will also possible to let Notification shows correctly)