(finished TODO will be in Completed.md, only search if necessary)
(UI design generally should follow DESIGN.md)

### TODO 1: basic feature implementations, On top clock (Completed)

### TODO 2: setting window (Completed)
- [ ] increase setting window size to discord like, which mainly for future better add-on report (I will want to let add-on counter can show graph and other better TODO list display, this just mention for design not ask for do in this time), which I expect in add-on will have right side discord user like which function as now's layout configure, and remove edit let user click specific add-on will show the detail or any information in middle (which right side only handle layout, on/off, adding add-on). Follow DESIGN.md. For clock, Shortcuts, General as spent sometimes to design improvements (please search internet if there is Alpine.js example for references) based on larger setting window size (now can have better separation of setting to put related setting together to let UI more readable for user)

### TODO 3: Clock tab in setting (Partially archive in Completed)
- [x] add default transparency settings (not when mouse on one, is default transparency, which by default is 0%), this transparency is including add-on (not include sub menu and palette)
- [x] a switch of that only show clock when reach on the hour, and if that is on also have another option to also shows on 30, which default is off, and when that switch on will show 1 minute long and hide, the hide is include add-on, but if turn on mouse palette that will still appear

### TODO 4: General tab in setting (Completed)

### TODO 5: Add-on tab (Partially archive in Completed)
- [ ] Add-on improvements: Counter rename to Tracker: Automatically detect active use of user-configured apps or websites in TopClock. Decide how to detect a running source, define "active use," measure CPU/memory cost, and check Microsoft Store requirements before implementation. for future when user manually start/pause for count up or down the session will be consider as manual (or give this type a better name). Its Details view assigns each configured source a count-up or count-down type. Record when each source is active, its type, each session, overall time, and per-source totals for future graphs. The clock shows only the currently active source's session in `HH:MM:SS`, starting at zero each time; it does not show the aggregate. Follow Counter's color treatment. Offer auto-hide when no configured source is active (default off), and show a yellow setup reminder when no source is configured. If Tracker is combined and inactive, show only the other member while keeping its alignment. TopClock alone originates detection-based Start/Stop; a future web client may display synced status or history but cannot detect local activity. Tracker storage and detection are separate from the Counter database change. See the [connected time concept](concept/CONNECTED_TIME_MODEL.md). (for future web services is not mandatory web services, the main different between user sync with or not is web will have complete graph, leaderboard, report)
- [x] Add-on Counter database change: Add local Counter transition and interval history for future graphs while preserving its signed balance and current behavior. This is the first database step, distinct from Tracker's future source detection and per-app history. Follow the [Counter database implementation plan](plan/COUNTER_DATABASE_CHANGE.md).
- [ ] Add-on Todo List: add a Todo list add-on that in setting page can add new or set complete, completed one will stay for few minutes after mark completed and auto put that to achieve after that, for on top UI it is not combine able and when user click specific TODO with ctrl it means mark complete and the one mark completed should go to the button, for sub menu and palette should be possible to add new and like other add-on have show and hide switch, and in setting have another feature that will have `only display when pressing Interaction Modifier mode` (also will add to other so design architecture for long term reuseable way), and have a feature that can set daily, weekly, monthly TODO, or set daily in specific day, for sub menu and palette's add new only means add a TODO it will shows a screen to do that for TODO have name, due date, repeat (daily weekly monthly) description, default is no due date no repeat which after user reach that add TODO window user normally just need to type what directly and press enter if they don't want to do anything, TODO list display can set that display today only or include any week in future (default display up to 2 weeks), for on top UI of each TODO left most is place to mark done middle is name right most is an color ball indicator that gray means no due date red mean overdue yellow means due Today Blue means any other that have due date, the order is overdue -> gray -> due today -> any other, when ctrl + click mark done means mark done but when click TODO itself means open a card that include detail info about that. Also be consider about UI design in on top because to much word might be hard to read, default will let `only display when pressing Interaction Modifier mode` stay on, and have a background window for that TODO (find a better design that with dark color but also modern a little bit transparent style), for now that background don't use in always shows mode
- [ ] every add-on will have `only display when pressing Interaction Modifier mode`, default is off, and is separate with different add-on

### TODO 6: Rename project, fix Readme, add icon (Completed)

### TODO 7: Shortcut Tab (Completed)

### TODO 8: Update system (Completed)

### TODO9: code structure maintain (Completed)

### TODO10: Publish (Completed)

### TODO 11: Pages (Completed)

### TODO 12: Mouse palette (Completed)
