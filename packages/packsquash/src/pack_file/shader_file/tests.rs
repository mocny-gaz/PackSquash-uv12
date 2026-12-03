use crate::pack_file::util::BOM_UTF8;
use pretty_assertions::assert_eq;
use std::fmt::Debug;
use tokio_stream::StreamExt;
use tokio_test::io::Builder;

use super::*;

static FRAGMENT_SHADER_DATA: &[u8] = include_bytes!("example.fsh");
static NON_TRANSFORMABLE_SHADER_DATA: &[u8] = include_bytes!("example_non_transformable.glsl");
static FALSE_POSITIVE_SYNTAX_ERROR: &[u8] = include_bytes!("example_false_positive_parse_error.glsl");
static FALSE_POSITIVE_MISSING_MAIN: &[u8] = include_bytes!("example_false_positive_missing_main.fsh");

/// Processes the given input data as a [ShaderFile], using the provided settings,
/// expecting a successful result that equals the expected string.
#[allow(clippy::too_many_arguments)]
async fn successful_process_test<T: Extractable<TranslationUnit> + PartialEq + Debug + 'static>(
	input_data: &[u8],
	add_bom: bool,
	settings: ShaderFileOptions,
	is_vertex_or_fragment_shader: bool,
	is_top_level_translation_unit: bool,
	expect_parseable_input_and_equal_ast_after_processing: bool,
	expect_smaller_file_size: bool,
	expect_output_equal_to_input: bool
) {
	let shader_parser = Parser::new();

	let input_data_str = std::str::from_utf8(input_data);

	let input_data_with_maybe_bom = if add_bom {
		let mut input_data = input_data.to_vec();
		input_data.splice(0..0, BOM_UTF8);
		Cow::Owned(input_data)
	} else {
		Cow::Borrowed(input_data)
	};

	let data_stream = ShaderFile {
		read: Builder::new().read(&input_data_with_maybe_bom).build(),
		file_length_hint: input_data_with_maybe_bom.len(),
		is_vertex_or_fragment_shader,
		optimization_settings: settings
	}
	.process();

	let process_result: Vec<(Cow<'static, str>, BytesMut)> = data_stream
		.map(|result| result.expect("No error should happen while decoding"))
		.collect()
		.await;

	let mut data = Vec::with_capacity(input_data_with_maybe_bom.len());
	for (_, partial_data) in process_result {
		data.extend_from_slice(&partial_data);
	}

	let output_data_str = std::str::from_utf8(&data);

	eprintln!(
		"Processed shader source:\n--------------------\n{}\n--------------------",
		output_data_str.as_ref().unwrap_or(&"<NOT UTF-8>")
	);

	assert!(!data.is_empty(), "Some data was expected for this input");

	if expect_parseable_input_and_equal_ast_after_processing {
		let input_ast = shader_parser
			.parse::<T>(input_data, is_top_level_translation_unit)
			.expect("The test input data should be a valid GLSL symbol");

		let processed_ast = shader_parser
			.parse::<T>(&data, is_top_level_translation_unit)
			.expect("The result should be a valid GLSL symbol");

		assert_eq!(
			input_ast, processed_ast,
			"The processed translation unit should represent the same AST as the input"
		);
	}

	assert!(
		!expect_smaller_file_size || data.len() < input_data.len(),
		"The processed shader file should be smaller than the original"
	);

	assert!(
		!expect_output_equal_to_input || input_data_str == output_data_str,
		"The processed shader file should be the same as the original"
	);
}

#[tokio::test]
async fn minifying_works() {
	successful_process_test::<TranslationUnit>(
		FRAGMENT_SHADER_DATA,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		true,  // Smaller size
		false  // Different output text
	)
	.await
}

#[tokio::test]
async fn minifying_with_bom_works() {
	successful_process_test::<TranslationUnit>(
		FRAGMENT_SHADER_DATA,
		true, // Add BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		true,  // Smaller size
		false  // Different output text
	)
	.await
}

#[tokio::test]
async fn prettifying_works() {
	successful_process_test::<TranslationUnit>(
		FRAGMENT_SHADER_DATA,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Prettify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		false, // Same/bigger size
		false  // Different output text
	)
	.await
}

#[tokio::test]
async fn passthrough_works() {
	successful_process_test::<TranslationUnit>(
		FRAGMENT_SHADER_DATA,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::KeepAsIs,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		false, // Same size
		true   // Same output text
	)
	.await
}

#[tokio::test]
async fn invalid_input_is_handled() {
	let mut data_stream = ShaderFile {
		read: Builder::new().read(&[]).build(),
		file_length_hint: 0,
		is_vertex_or_fragment_shader: true,
		optimization_settings: Default::default()
	}
	.process();

	data_stream
		.next()
		.await
		.expect("Expected some result for this input")
		.expect_err("Expected an error for this input");
}

#[tokio::test]
async fn minifying_is_averted_when_preprocessor_expansion_would_be_incomplete() {
	successful_process_test::<TranslationUnit>(
		NON_TRANSFORMABLE_SHADER_DATA,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		false, // Same size
		true   // Same output text
	)
	.await
}

#[tokio::test]
async fn tentative_parsing_errors_are_not_fatal() {
	successful_process_test::<TranslationUnit>(
		FALSE_POSITIVE_SYNTAX_ERROR,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		false, // The input AST cannot be constructed
		false, // Same size
		true   // Same output text
	)
	.await;

	successful_process_test::<TranslationUnit>(
		FALSE_POSITIVE_MISSING_MAIN,
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		false, // The input AST cannot be constructed
		false, // Same size
		true   // Same output text
	)
	.await;
}

#[tokio::test]
async fn include_shaders_may_not_be_translation_units() {
	successful_process_test::<Expr>(
		b"1 + 1",
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		false, // Include shader
		false, // Not top-level
		true,  // The output AST should match the input AST
		true,  // Smaller size
		false  // Different output text
	)
	.await
}

#[tokio::test]
async fn include_shaders_with_preprocessor_directives_are_passed_through() {
	successful_process_test::<Expr>(
		b"#define LOVE:\nyou + me",
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		false, // Include shader
		false, // Not top-level
		true,  // The output AST should match the input AST
		false, // Smaller size
		true   // Same output text
	)
	.await
}

static INCLUDE_DIRECTIVE_SHADERS: [&[u8]; 4] = [
	// Minecraft 26.3 and later, with quotes
	b"#version 330\n\n#include \"minecraft:fog.glsl\"\n\nout vec4 fragColor;\n\nvoid main() {\n\tfragColor = vec4(1.0);\n}\n",
	// With angle brackets
	b"#version 330\n\n#include <fog.glsl>\n\nout vec4 fragColor;\n\nvoid main() {\n\tfragColor = vec4(1.0);\n}\n",
	// With the extension that defines the directive, and spaces around the directive name
	b"#version 330\n#extension GL_GOOGLE_include_directive : enable\n\n  #  include \"fog.glsl\"\n\nout vec4 fragColor;\n\nvoid main() {\n\tfragColor = vec4(1.0);\n}\n",
	// Windows line endings
	b"#version 330\r\n#include \"fog.glsl\"\r\nout vec4 fragColor;\r\nvoid main() {\r\n\tfragColor = vec4(1.0);\r\n}\r\n"
];

#[tokio::test]
async fn shaders_with_include_directives_are_copied_as_is() {
	for strategy in [
		ShaderSourceTransformationStrategy::Minify,
		ShaderSourceTransformationStrategy::Prettify,
		ShaderSourceTransformationStrategy::KeepAsIs
	] {
		for shader in INCLUDE_DIRECTIVE_SHADERS {
			successful_process_test::<TranslationUnit>(
				shader,
				false, // No BOM
				ShaderFileOptions {
					source_transformation_strategy: strategy,
					..Default::default()
				},
				true,  // Fragment shader
				true,  // Top-level TU
				false, // The input can't be parsed without expanding the directive
				false, // Same size
				true   // Same output text
			)
			.await
		}
	}
}

#[tokio::test]
async fn shaders_with_include_directives_do_not_confuse_other_shaders() {
	// A word that merely starts like the directive is not the directive
	successful_process_test::<TranslationUnit>(
		b"#version 330\nout vec4 fragColor;\n// #include <not_a_directive.glsl>\nvoid main() {\n\tfragColor = vec4(1.0);\n}\n",
		false, // No BOM
		ShaderFileOptions {
			source_transformation_strategy: ShaderSourceTransformationStrategy::Minify,
			..Default::default()
		},
		true,  // Fragment shader
		true,  // Top-level TU
		true,  // The output AST should match the input AST
		true,  // Smaller size
		false  // Different output text
	)
	.await
}

async fn minify_renaming_locals(source: &str) -> String {
	let output: Vec<(Cow<'static, str>, BytesMut)> = ShaderFile {
		read: Builder::new().read(source.as_bytes()).build(),
		file_length_hint: source.len(),
		is_vertex_or_fragment_shader: true,
		optimization_settings: ShaderFileOptions {
			rename_local_variables: true,
			..Default::default()
		}
	}
	.process()
	.map(|result| result.expect("No error should happen while decoding"))
	.collect()
	.await;

	let output = String::from_utf8(
		output
			.into_iter()
			.flat_map(|(_, data)| data.to_vec())
			.collect()
	)
	.unwrap();
	eprintln!("{output}");
	output
}

#[tokio::test]
async fn renaming_locals_shortens_parameters_and_locals() {
	let output = minify_renaming_locals(
		"#version 150\nuniform float GameTime;\nout vec4 fragColor;\n\
		float helper(float inputValue, float otherValue) {\n\
		\tfloat result = inputValue * otherValue;\n\treturn result;\n}\n\
		void main() {\n\tfloat localValue = GameTime;\n\
		\tvec4 colorValue = vec4(helper(localValue, 2.0));\n\tfragColor = colorValue;\n}\n"
	)
	.await;

	for name in [
		"inputValue",
		"otherValue",
		"result",
		"localValue",
		"colorValue"
	] {
		assert!(!output.contains(name), "{name} should be renamed");
	}
	for name in ["GameTime", "fragColor", "helper", "main"] {
		assert!(output.contains(name), "{name} should be kept");
	}
}

#[tokio::test]
async fn renaming_locals_keeps_names_declared_outside_the_function() {
	let output = minify_renaming_locals(
		"#version 150\nuniform float Scale;\nout vec4 fragColor;\n\
		void main() {\n\tfloat value = Scale;\n\t{\n\t\tfloat Scale = value * 2.0;\n\t\tvalue = Scale;\n\t}\n\
		\tfragColor = vec4(value);\n}\n"
	)
	.await;

	assert!(output.contains("Scale=") && output.contains("=Scale"));
	assert!(!output.contains("value"));
}

#[tokio::test]
async fn renaming_locals_does_not_touch_member_selections() {
	let output = minify_renaming_locals(
		"#version 150\nout vec4 fragColor;\n\
		void main() {\n\tvec3 xyz = vec3(1.0);\n\tvec4 other = vec4(0.5);\n\
		\tvec3 mixed = other.xyz + xyz;\n\tfragColor = vec4(mixed, other.w);\n}\n"
	)
	.await;

	assert!(output.contains("other.xyz") || output.contains(".xyz"));
	assert!(!output.contains("vec3 xyz") && !output.contains("mixed") && !output.contains("other"));
}

#[tokio::test]
async fn renaming_locals_skips_functions_that_declare_structs() {
	let output = minify_renaming_locals(
		"#version 150\nout vec4 fragColor;\n\
		void main() {\n\tstruct Pair { float first; float second; };\n\
		\tPair somePair = Pair(1.0, 2.0);\n\tfragColor = vec4(somePair.first + somePair.second);\n}\n"
	)
	.await;

	assert!(output.contains("somePair"));
}
