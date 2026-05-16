import {useState} from "react";
import * as d3 from "d3";
import UnselectedNode from "./UnselectedNode";
import InfoBox from "./InfoBox";
function Node ({
	topic,
	setCurrentTopic,
	setSubject,
	addSubtopic,
	selected
}) {
	
	function getNode() {
		switch (selected) {
			case false:
				return <UnselectedNode topic={topic} select={() => setCurrentTopic(topic.data.id)}/>
				break;
		default:
				return <InfoBox setSubject={setSubject} topic={topic} setCurrentTopic={setCurrentTopic}/>;
				break;
		}

	}
	return (
		getNode()
	)
}

export default Node;
