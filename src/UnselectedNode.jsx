import * as d3 from "d3";
import { CurrentTopicContext } from "./App";
import {useContext} from "react";
import { movingTopicContext } from "./Tree";
function UnselectedNode ({
	topic,
	getRadius,
}) {
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	const { movingTopic, setMovingTopic } = useContext(movingTopicContext)

	function select() {
		if (!movingTopic) {
			setCurrentTopic(topic.data.id)
		}
	}	

	function getColour(d) {
		// interpolate between red and green based on the value
		// value should be between 0 and 1
		let value = d.data.understanding / 100;
		var ret = d3.interpolateRgbBasis(["rgb(255, 0, 0)", "rgb(255, 255, 0)", "rgb(0, 255, 0)"])(value);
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
