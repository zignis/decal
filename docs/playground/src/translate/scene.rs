use super::{
    Translator,
    control_flow::{
        Arm,
        Body,
    },
    script_name,
    unsupported,
};
use decal_syntax::{
    CtrlExpr,
    CtrlExprIf,
    ElseBranch,
    Node,
    NodeBody,
    NodeChild,
    SceneTree,
};
use syn::{
    Error,
    Result,
    ext::IdentExt,
};

/// Variables of the scene and the node that children are added to.
pub(super) struct Parent {
    scene: String,
    node: String,
}

impl Translator {
    /// Writes the scene of a `decal!` macro.
    pub(super) fn scene(&mut self, tree: &SceneTree) -> Result<()> {
        let SceneTree { root } = tree;

        if root.is_scene() || root.is_snippet() {
            return Err(Error::new(
                root.name.span(),
                format!("`{}` cannot be the root of a scene", root.name),
            ));
        }

        let parent = Parent {
            scene: self.temp(),
            node: self.temp(),
        };

        self.push(&format!(
            "{{ let {} = {}(",
            parent.scene,
            script_name("Scene::new")
        ));
        self.node(root)?;
        self.push(&format!(
            ");\nlet {} = {}.root_id();\n",
            parent.node, parent.scene
        ));
        self.nodes(root.children(), &parent)?;
        self.push(&format!("{} }}", parent.scene));
        Ok(())
    }

    /// Writes the calls that add nodes to a parent.
    pub(super) fn nodes(&mut self, nodes: &[NodeChild], parent: &Parent) -> Result<()> {
        for child in nodes {
            match child {
                NodeChild::Node(node) => self.child(node, parent)?,
                NodeChild::CtrlExpr(expr) => self.nodes_control_flow(expr, parent)?,
            }
        }

        Ok(())
    }

    fn child(&mut self, node: &Node, parent: &Parent) -> Result<()> {
        if let Some(NodeBody::Snippet(block)) = &node.body {
            return self.stmts(&block.stmts);
        }

        if node.is_scene() {
            self.mark(node.name.span());
            self.push(&format!("{}.append_scene({}, ", parent.scene, parent.node));
            self.list(&node.args)?;
            self.push(");\n");
            return Ok(());
        }

        let child = Parent {
            scene: parent.scene.clone(),
            node: self.temp(),
        };

        self.push(&format!(
            "let {} = {}.append_child({}, ",
            child.node, parent.scene, parent.node
        ));
        self.node(node)?;
        self.push(");\n");
        self.nodes(node.children(), &child)
    }

    /// Writes a node without its children.
    fn node(&mut self, node: &Node) -> Result<()> {
        self.mark(node.name.span());
        self.push(&script_name(&format!("{}::new", node.name)));
        self.push("(");
        self.list(&node.args)?;
        self.push(")");

        for method in &node.methods {
            self.push(".");
            self.mark(method.name.span());
            self.push(&method.name.unraw().to_string());
            self.push("(");
            self.list(&method.args)?;
            self.push(")");
        }

        self.push(".finish()");
        Ok(())
    }

    fn nodes_control_flow(&mut self, expr: &CtrlExpr, parent: &Parent) -> Result<()> {
        let nodes = |children| Body::Nodes(children, parent);

        match expr {
            CtrlExpr::If(expr) => self.nodes_if(expr, parent)?,
            CtrlExpr::Match(expr) => {
                let arms = expr.arms.iter().map(|arm| Arm {
                    pat: &arm.pat,
                    guard: arm.guard.as_ref().map(|(_, guard)| &**guard),
                    body: nodes(std::slice::from_ref(&arm.body)),
                });
                self.match_arms(&expr.expr, arms)?;
            }
            CtrlExpr::ForLoop(expr) => {
                self.check_label(&expr.label)?;
                self.for_loop(&expr.pat, &expr.expr, nodes(&expr.body.items))?;
            }
            CtrlExpr::While(expr) => {
                self.check_label(&expr.label)?;
                self.while_loop(&expr.cond, nodes(&expr.body.items))?;
            }
            CtrlExpr::Loop(expr) => {
                self.check_label(&expr.label)?;
                self.endless_loop(nodes(&expr.body.items))?;
            }
            CtrlExpr::Break(expr) => {
                self.check_label(&expr.label)?;
                self.push("break;");
            }
        }

        self.push("\n");
        Ok(())
    }

    pub(super) fn nodes_if(&mut self, expr: &CtrlExprIf, parent: &Parent) -> Result<()> {
        let body = Body::Nodes(&expr.then_branch.items, parent);
        let otherwise = expr.else_branch.as_ref().map(|(_, branch)| match branch {
            ElseBranch::If(expr) => Body::NodesIf(expr, parent),
            ElseBranch::Else(children) => Body::Nodes(&children.items, parent),
        });

        self.if_else(&expr.cond, body, otherwise)
    }

    /// rhai has no loop labels.
    pub(super) fn check_label(&self, label: &Option<impl quote::ToTokens>) -> Result<()> {
        match label {
            Some(label) => Err(unsupported(label)),
            None => Ok(()),
        }
    }
}
