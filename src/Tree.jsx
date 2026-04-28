import { useState, useEffect, useRef} from "react";
import * as d3 from "d3";
import InfoBox from "./InfoBox"
function Tree({
  data,
  width = 640,
  height = 400,
}) {
	let container = useRef("container");
	let [dragging, setDragging] = useState(false);
	let [svgTransformX, setSvgTransformX] = useState(width/2);
	let [svgTransformY, setSvgTransformY] = useState(height/2);
	let [radius, setRadius] = useState(height/2)
	let g = useRef("g")
	function colour_interpolate(value) {
		// interpolate between red and green based on the value
		// value should be between 0 and 1
		var ret = d3.interpolate("rgb(255, 0, 0)", "rgb(0, 255, 0)")(value);
		return ret
	}
	function onMouseDown (e) {
		if (e.button===0){setDragging(true)}
	}

	function onMouseMove(e) {
		if (!dragging) {return}
		setSvgTransformX(svgTransformX + e.movementX)
		setSvgTransformY(svgTransformY + e.movementY)
	}
	function onMouseUp (e) {
		
		if (e.button===0){setDragging(false)}
	}
	function onMouseOut (e) {
		setDragging(false)
	}

	function getRadius (d) {
		return d.data.difficulty + 10
	}
	useEffect(() => {
		if (data !== null) {
			var nodes = d3.hierarchy(data.root,
				function(d) {
					return d.subtopics;
				}
			);
			var cluster = d3.cluster().size([360, radius]);

			nodes = cluster(nodes);



			var lineGen = d3.lineRadial()
				.angle(d => d.x * Math.PI / 180)
				.radius(d => d.y)

			d3.select(g.current).selectAll(".link").remove()
			var link = d3.select(g.current).selectAll(".link")
				.data(nodes.links()).enter()
				.append("path")
				.classed('link', true)
				.attr('stroke', "darkgray")
				.attr('stroke-width', 2)
				.attr("d", (d) => lineGen([d.target, d.source]));
			
			d3.select(g.current).selectAll(".node").remove()

			
			var node = d3.select(g.current).selectAll(".node")
				.data(nodes.descendants()).enter()
				.append("g")
				.classed("node", true)
				.attr("x", 0)
				.attr("y", (d) => -d.y - getRadius(d))
				.attr("transform", (d) => "rotate(" + d.x + ", 0, 0) translate(" + 0 + "," + -d.y +") " );

			node.append("circle")
				.attr("cx", 0)
				.attr("cy", 0)
			 	.attr("r", (d) => getRadius(d))
			 	.attr("fill", (d) => colour_interpolate((d.data.understanding/d.data.difficulty)))

			node.append("text")
				.attr("dy", (d) => -getRadius(d)) 
				.style("text-anchor", "middle")
				.attr("x", 0)
				.attr("transform", (d) => "rotate(" + -d.x + ", 0, 0)" )
				.text( (d) => d.data.name)

		}
	}, [data, container])
	return (
		<div ref={container} width="200" height="300">
			<svg width={width} height={height} onMouseOut={onMouseOut} onMouseMove={onMouseMove} onMouseDown={onMouseDown} onMouseUp={onMouseUp}>
			     <g ref={g} transform={"translate(" + svgTransformX + "," + svgTransformY + ")"}>
			     </g>
			</svg>
			<InfoBox node={null}/>
		</div>
	)
}

export default Tree;
