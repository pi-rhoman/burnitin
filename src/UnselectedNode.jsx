import * as d3 from "d3";
import { CurrentTopicContext } from "./App";
import {useContext} from "react";

function UnselectedNode ({
	topic,
}) {
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)

	function select() {
		setCurrentTopic(topic.data.id)
	}	
	function getRadius(topic){
		// return the radius of a node given a topic 
		return topic.data.difficulty + 10;
	}

	function getColour(d) {
		// interpolate between red and green based on the value
		// value should be between 0 and 1
		let value = d.data.understanding / 100;
		var ret = d3.interpolate("rgb(255, 0, 0)", "rgb(0, 255, 0)")(value);
		return ret
	}
	return (
		<g  
			transform={`rotate(${topic.x}, 0, 0) translate( 0, ${-topic.y}) `}
			> 
			<circle 
				cx={0} 
				cy={0} 
				r={getRadius(topic)} 
				fill={getColour(topic)}
				onClick={select}
			/>
			<text 
				x={0} 
				y={0} 
				transform={"rotate(" + -topic.x + ", 0, 0)"} 
				style={{WebkitUserSelect:"none",
					textAnchor:"middle",
					dominantBaseline:"middle"}}
				onClick={select}
			>
				{topic.data.name}
			</text>
		</g>
	)
}

export default UnselectedNode;
