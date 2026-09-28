import {useEffect, useState, useContext} from "react";
import { listen } from "@tauri-apps/api/event";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
import { CurrentTopicContext } from "./App";
function Node ({
	topic,
}) {

	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	function getNode() {
		switch (currentTopic === topic.data.id) {
			case false:
				return <UnselectedNode topic={topic} />
		default:
				return <InfoBox topic={topic}/>;
		}

	}

	return (
		getNode()
	)
}

export default Node;
