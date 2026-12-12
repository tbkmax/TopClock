# Counter away detection

Counter's **Away detection** card has an on/off switch, an idle threshold, a response window, and **Keep counting when I return**. Away detection is on by default. The default threshold is 60 minutes without keyboard or mouse input; the default response window is five minutes. The two durations can be changed to 1–240 and 1–60 minutes respectively. **Reset to defaults** restores both durations and turns on Away detection and Keep counting when I return; it is available even when Away detection is off.

When the threshold is reached, TopClock shows its own “Are you still there?” popup with a countdown. Move the mouse or type before the countdown ends to respond. The popup briefly changes to a return result so you can tell TopClock detected the input.

With **Keep counting when I return** on (the default), a timely response dismisses the popup and the current Counter run keeps all elapsed time. With the switch off, a timely response stops Counter and removes time since the last input. If nobody responds before the countdown expires, Counter stops and removes time since the last input under either choice. It never restarts automatically after a stop.

Sleep, session lock, display off, and a running screen saver stop Counter without asking. Sleep, lock, and display-off events are timestamped when Windows reports them; screen saver state is sampled, so its stop can lag by up to about five seconds. Time through the detected transition is kept.

TopClock cannot distinguish being away from reading or watching a video without input. For a long reading or video session, moving the mouse during the prompt keeps Counter running when **Keep counting when I return** is on. You can also change either duration or turn Away detection off.

The check runs locally. It reads only the Windows last-input time and the listed system state signals; it does not record keys, mouse positions, media, browser tabs, application names, or activity samples, and it does not send them over the network. Counter's existing run history records a Stop when one occurs. TopClock's local `notifications.db` retains the prompt and result in its existing notification inbox, subject to the normal notification retention setting.
