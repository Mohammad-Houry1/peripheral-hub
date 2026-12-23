import React from "react";
import Panel from "../../../components/Panel";
import Row from "../../../components/Row";
import SectionTitle from "../../../components/SectionTitle";
import css from "./FanCard.module.css";

// A fan told to turn that stands still is worth seeing, so only a resting one is "Stopped".
const spin = ({ rpm, percent }) =>
  !rpm && !percent
    ? rpm == null && percent == null
      ? "Unknown"
      : "Stopped"
    : [
        rpm != null && `${rpm.toLocaleString("en-US")} RPM`,
        percent != null && `${percent}%`,
      ]
        .filter(Boolean)
        .join(", ");

export default function FanCard({ card, running }) {
  return (
    <Panel>
      <SectionTitle
        title={card.name}
        description={
          card.manual && !running
            ? "These fans are held at a fixed speed, probably by another program."
            : card.lowest == null && "The app can only show these fans."
        }
      />
      <Row name="Temperature">
        <span className={css.value}>
          {card.heat == null ? "Unknown" : `${card.heat}°C`}
        </span>
      </Row>
      {card.fans.map((fan, i) => (
        <Row key={i} name={card.fans.length > 1 ? `Fan ${i + 1}` : "Fan"}>
          <span className={css.value}>{spin(fan)}</span>
        </Row>
      ))}
    </Panel>
  );
}
