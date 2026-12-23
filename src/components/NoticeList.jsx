import React from "react";
import { Battery, Bell, CircleAlert, Usb } from "lucide-react";
import { time } from "../readings";
import Empty from "./Empty";
import Row from "./Row";
import css from "./NoticeList.module.css";

const icons = { battery: Battery, device: Usb, warning: CircleAlert };
export default function NoticeList({ notices }) {
  if (!notices.length)
    return (
      <Empty title="No notifications yet">
        Battery and device events will appear here.
      </Empty>
    );
  return (
    <>
      {notices.map((n, i) => {
        const Icon = icons[n.kind] || Bell;
        return (
          <Row
            key={`${n.time}-${i}`}
            name={
              <>
                <Icon size={16} className={css.icon} data-kind={n.kind} />
                {n.title}
              </>
            }
            text={n.body}
          >
            <time>{time(n.time)}</time>
          </Row>
        );
      })}
    </>
  );
}
