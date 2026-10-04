import {useEffect, useState, useContext} from "react";
import { listen } from "@tauri-apps/api/event";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
import { CurrentTopicContext } from "./App";
import { movingTopicContext } from "./Tree";
function Node ({
	topic,
	getRadius,
}) {

	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	const { movingTopic, setMovingTopic } = useContext(movingTopicContext)
	function getNode() {
		switch (currentTopic === topic.data.id) {
			case false:
				return <UnselectedNode topic={topic} getRadius={getRadius} />
		default:
				return <InfoBox topic={topic}/>;
		}

	}

	return (
		getNode()
	)
}

export default Node;
