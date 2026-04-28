import { useState, useEffect, useRef} from "react";
import * as d3 from "d3";
import InfoBox from "./InfoBox"
function Tree({
  data,
  width = 640,
  height = 400,
  marginTop = 30,
  marginRight = 30,
  marginBottom = 30,
  marginLeft = 30
}) {
	let container = useRef("container");
	let g = useRef("g")
	function colour_interpolate(value) {
		// interpolate between red and green based on the value
		// value should be between 0 and 1
		var ret = d3.interpolate("rgb(255, 0, 0)", "rgb(0, 255, 0)")(value);
		console.log(ret);
		return ret
	
	}
	useEffect(() => {
		if (data !== null) {
			var nodes = d3.hierarchy(data.root,
				function(d) {
					return d.subtopics;
				}
			);
			var treemap = d3.tree().size([width, height]);

			nodes = treemap(nodes);

			d3.select(g.current).selectAll(".link").remove()
			var link = d3.select(g.current).selectAll(".link")
    				.data(nodes.descendants().slice(1))
				.enter().append("line")
				.attr("class", "link")
				.style("stroke", "black")
				.attr("x1", (d) => d.x)
				.attr("x2", (d) => d.parent.x)
				.attr("y1", (d) => d.y)
				.attr("y2", (d) => d.parent.y);
			d3.select(g.current).selectAll(".node").remove()

			var node = d3.select(g.current).selectAll(".node")
				.data(nodes.descendants())
				.enter().append("g")
				.attr("class", function(d) { 
					return "node" + 
					(d.children ? " node--internal" : " node--leaf"); })
				.attr("transform", function(d) { 
					return "translate(" + d.x + "," + d.y + ")"; });

			node.append("circle")
				.attr("r", (d) => d.data.difficulty)
				.attr("fill", (d) => colour_interpolate(d.data.understanding/5));

			node.append("text")
				.style("text-anchor", "start") 
				.style("text-align", "center")
				.attr("dx", (d) => d.data.difficulty)
				.text((d) => d.data.name)

		}
	}, [data, container])
	return (
		<div ref={container} width="200" height="300">
			<svg width="100%" height="100%">
			     <g ref={g} transform={"translate(" + marginLeft + "," + marginTop + ")"}>
			     </g>
			</svg>
			<InfoBox node={null}/>
		</div>
	)
}

export default Tree;
