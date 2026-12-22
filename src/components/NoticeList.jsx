import React from "react";
import { Battery, Bell, CircleAlert, Usb } from "lucide-react";
import { time } from "../readings";
import css from "../App.module.css";

const noticeIcons = { battery: Battery, device: Usb, warning: CircleAlert };
function NoticeIcon({ kind }) {
  const Icon = noticeIcons[kind] || Bell;
  return (
    <div className={css.noticeIcon} data-kind={kind}>
      <Icon size={16} />
    </div>
  );
}
export default function NoticeList({ notices }) {
  return notices.length ? (
    <div className={css.noticeList}>
      {notices.map((n, i) => (
        <div className={css.notice} key={`${n.time}-${i}`}>
          <NoticeIcon kind={n.kind} />
          <div>
            <strong>{n.title}</strong>
            <p>{n.body}</p>
            <small>{time(n.time)}</small>
          </div>
        </div>
      ))}
    </div>
  ) : (
    <div className={css.empty}>
      <Bell size={26} />
      <strong>No notifications yet</strong>
      <span>Battery and device events will appear here.</span>
    </div>
  );
}
