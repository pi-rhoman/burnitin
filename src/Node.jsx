import {useEffect, useState, useContext} from "react";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
import { CurrentTopicContext } from "./App";
function Node ({
	topic,
	getRadius,
}) {

	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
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
