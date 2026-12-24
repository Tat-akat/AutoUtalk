// 路径约定：脚本放在 utalk/src/（console/、tools/ 里的也 import 这里），utalk/ 是默认数据目录。
//   ROOT = utalk/ 目录：随包代码与默认配置（src/ console/ tools/ config/ extension/ bin/ ucampus/）都在它下面
//   DATA = 运行时数据目录：环境变量 UTALK_HOME 指定的账号环境；没设就是 ROOT
//   SEED = 随包默认配置（config/），只在环境自己的同名文件不存在时兜底
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

export const HERE = dirname(fileURLToPath(import.meta.url));
export const ROOT = resolve(HERE, '..');
export const DATA = process.env.UTALK_HOME ? resolve(process.env.UTALK_HOME) : ROOT;
export const SEED = join(ROOT, 'config');
